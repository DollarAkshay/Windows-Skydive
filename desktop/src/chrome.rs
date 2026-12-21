use winreg::{RegKey, enums::HKEY_CURRENT_USER};

const EXTENSION_ID: &str = "dkgpkfclcdcjdpodmhkdmkdjfkjomkmd";

fn store_url() -> String {
    format!("https://chromewebstore.google.com/detail/{EXTENSION_ID}")
}

#[tauri::command]
pub fn open_extension_store() -> Result<(), String> {
    let url: Vec<u16> = store_url().encode_utf16().chain([0]).collect();
    let result = unsafe {
        windows_sys::Win32::UI::Shell::ShellExecuteW(
            std::ptr::null_mut(),
            windows_sys::w!("open"),
            url.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        )
    };
    if result as isize <= 32 {
        return Err(store_url());
    }
    Ok(())
}

#[tauri::command]
pub fn register_browser_host() -> Result<(), String> {
    register_host().map_err(|error| format!("Could not register the browser connection. {error}"))
}

fn register_host() -> std::io::Result<()> {
    let manifest = crate::data_dir().join("browser-host.json");
    let host = serde_json::json!({
        "name":"dev.dollarakshay.skydive",
        "description":"Windows Skydive browser connection",
        "path":std::env::current_exe()?,
        "type":"stdio",
        "allowed_origins":[format!("chrome-extension://{EXTENSION_ID}/")]
    })
    .to_string();
    if std::fs::read_to_string(&manifest).as_deref().ok() != Some(host.as_str()) {
        std::fs::create_dir_all(crate::data_dir())?;
        std::fs::write(&manifest, host)?;
    }
    let user = RegKey::predef(HKEY_CURRENT_USER);
    for browser in [r"Google\Chrome", r"Microsoft\Edge", "Chromium"] {
        let path = format!(r"Software\{browser}\NativeMessagingHosts\dev.dollarakshay.skydive");
        let (key, _) = user.create_subkey(path)?;
        if key.get_value::<std::ffi::OsString, _>("").ok().as_deref() != Some(manifest.as_os_str())
        {
            key.set_value("", &manifest.as_os_str())?;
        }
    }
    Ok(())
}

#[test]
fn store_link_matches_the_extension() {
    assert_eq!(EXTENSION_ID.len(), 32);
    assert!(EXTENSION_ID.bytes().all(|b| (b'a'..=b'p').contains(&b)));
    assert!(store_url().ends_with(EXTENSION_ID));
}

// Chrome starts this EXE with its extension origin as argv[1]. Relay native
// messaging frames unchanged. Either closed stream ends the helper process.
pub fn native_host() -> bool {
    let Some(origin) = std::env::args_os().nth(1) else {
        return false;
    };
    if !origin.to_string_lossy().starts_with("chrome-extension://") {
        return false;
    }
    if origin != std::ffi::OsString::from(format!("chrome-extension://{EXTENSION_ID}/")) {
        return true;
    }
    let Ok(dir) = windows_skydive::config_dir() else {
        return true;
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap();
    let _ = runtime.block_on(relay(dir.join("browser.pipe")));
    // A blocked stdin read must not delay exit when the server closes.
    runtime.shutdown_background();
    true
}

fn open_pipe(
    file: &std::path::Path,
) -> std::io::Result<tokio::net::windows::named_pipe::NamedPipeClient> {
    let name = std::fs::read_to_string(file)?;
    let valid = name
        .strip_prefix(r"\\.\pipe\skydive-")
        .is_some_and(|key| key.len() == 32 && key.bytes().all(|b| b.is_ascii_hexdigit()));
    if !valid {
        return Err(std::io::ErrorKind::InvalidData.into());
    }
    tokio::net::windows::named_pipe::ClientOptions::new().open(name)
}

async fn relay(file: std::path::PathBuf) -> std::io::Result<()> {
    use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
    use tokio::time::{Duration, sleep, timeout};
    let mut input = BufReader::new(tokio::io::stdin());
    let mut output = tokio::io::stdout();
    // The published 0.1 extension waits silently for a query. It must never
    // receive a status message because it treats every message as a DOM read.
    let hello = timeout(Duration::from_secs(1), input.fill_buf()).await;
    let pipe = if let Ok(bytes) = hello {
        if bytes?.is_empty() {
            return Ok(());
        }
        let size = input.read_u32_le().await?;
        if size > 128 {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let mut request = vec![0; size as usize];
        input.read_exact(&mut request).await?;
        if serde_json::from_slice::<serde_json::Value>(&request)? != serde_json::json!({"hello":2})
        {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let mut last = "";
        loop {
            let connection = open_pipe(&file);
            let status = match &connection {
                Ok(_) => "connected",
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => "offline",
                Err(e) if e.raw_os_error() == Some(231) => "busy",
                Err(_) => "unavailable",
            };
            if status != last {
                let frame = serde_json::json!({"status":status}).to_string();
                output.write_u32_le(frame.len() as u32).await?;
                output.write_all(frame.as_bytes()).await?;
                output.flush().await?;
                last = status;
            }
            if let Ok(pipe) = connection {
                break pipe;
            }
            tokio::select! {
                _ = input.fill_buf() => return Ok(()),
                _ = sleep(Duration::from_secs(2)) => {}
            }
        }
    } else {
        open_pipe(&file)?
    };
    let (mut reader, mut writer) = tokio::io::split(pipe);
    tokio::select! {
        result = tokio::io::copy(&mut input, &mut writer) => result?,
        result = tokio::io::copy(&mut reader, &mut output) => result?,
    };
    Ok(())
}
