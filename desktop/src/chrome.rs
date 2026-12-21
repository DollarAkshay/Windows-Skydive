use std::os::windows::ffi::{OsStrExt, OsStringExt};
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0},
    System::{
        SystemInformation::GetSystemDirectoryW,
        Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
    },
    UI::Shell::{SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
};

const CHROME: &str = r"Google\Chrome";
const EDGE: &str = r"Microsoft\Edge";

const EXTENSION_ID: &str = "dkgpkfclcdcjdpodmhkdmkdjfkjomkmd";

fn detected_browsers() -> Vec<&'static str> {
    let roots: Vec<_> = ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(std::path::PathBuf::from)
        .collect();
    [
        ("Chrome", r"Google\Chrome\Application\chrome.exe"),
        ("Edge", r"Microsoft\Edge\Application\msedge.exe"),
        (
            "Brave",
            r"BraveSoftware\Brave-Browser\Application\brave.exe",
        ),
        ("Vivaldi", r"Vivaldi\Application\vivaldi.exe"),
        ("Chromium", r"Chromium\Application\chrome.exe"),
        ("Opera", r"Programs\Opera\opera.exe"),
        ("Opera GX", r"Programs\Opera GX\opera.exe"),
        ("Opera", r"Opera\opera.exe"),
        ("Opera GX", r"Opera GX\opera.exe"),
    ]
    .into_iter()
    .filter_map(|(name, path)| {
        roots
            .iter()
            .any(|root| root.join(path).is_file())
            .then_some(name)
    })
    .collect()
}

#[tauri::command]
pub fn browser_setup() -> &'static str {
    EXTENSION_ID
}

fn registrations(browsers: &[&str]) -> Vec<&'static str> {
    let mut keys = Vec::new();
    if browsers.contains(&"Chrome") || browsers.contains(&"Brave") {
        keys.push(CHROME);
    }
    if browsers.contains(&"Edge") {
        keys.push(EDGE);
    }
    keys
}

fn registry_exe() -> Result<std::path::PathBuf, String> {
    let mut path = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(path.as_mut_ptr(), path.len() as u32) } as usize;
    if len == 0 || len >= path.len() {
        return Err("Cannot locate the Windows system directory.".into());
    }
    Ok(std::path::PathBuf::from(std::ffi::OsString::from_wide(&path[..len])).join("reg.exe"))
}

// The elevated process can only register this build's store ID under fixed keys.
// Never accept a path, update URL or registry key from the frontend.
pub fn registration_mode() {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--register-browser-extensions")) {
        return;
    }
    let Ok(reg) = registry_exe() else {
        std::process::exit(1)
    };
    use std::os::windows::process::CommandExt;
    let mut success = true;
    for arg in args {
        let key = match arg.to_str() {
            Some("chrome") => CHROME,
            Some("edge") => EDGE,
            _ => std::process::exit(1),
        };
        success &= std::process::Command::new(&reg)
            .args([
                "add",
                &format!(r"HKLM\Software\{key}\Extensions\{EXTENSION_ID}"),
                "/v",
                "update_url",
                "/t",
                "REG_SZ",
                "/d",
                "https://clients2.google.com/service/update2/crx",
                "/reg:32",
                "/f",
            ])
            .creation_flags(0x08000000)
            .status()
            .is_ok_and(|s| s.success());
    }
    std::process::exit(if success { 0 } else { 1 });
}

#[tauri::command]
pub async fn install_browser_extension() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(install)
        .await
        .map_err(|_| "Browser registration task stopped.")?
}

fn install() -> Result<String, String> {
    register_host()?;
    let keys = registrations(&detected_browsers());
    if keys.is_empty() {
        return Ok(
            "Skydive is ready. Open the store link below in your browser to install the extension."
                .into(),
        );
    }
    let mut args = String::from("--register-browser-extensions");
    for key in keys {
        args.push_str(if key == EDGE { " edge" } else { " chrome" });
    }
    let path: Vec<_> = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .as_os_str()
        .encode_wide()
        .chain([0])
        .collect();
    let parameters: Vec<_> = args.encode_utf16().chain([0]).collect();
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC,
        lpVerb: windows_sys::w!("runas"),
        lpFile: path.as_ptr(),
        lpParameters: parameters.as_ptr(),
        ..Default::default()
    };
    unsafe {
        if ShellExecuteExW(&mut info) == 0 {
            return Err(format!(
                "Skydive is ready, but Windows could not start setup for all users ({}). Use the link below to install the extension in your browser.",
                std::io::Error::last_os_error()
            ));
        }
        let mut code = 1;
        let success = WaitForSingleObject(info.hProcess, INFINITE) == WAIT_OBJECT_0
            && GetExitCodeProcess(info.hProcess, &mut code) != 0
            && code == 0;
        CloseHandle(info.hProcess);
        if !success {
            return Err("Windows couldn’t finish setup for all browsers. Open the store link below in any browser that didn’t offer the extension.".into());
        }
    }
    Ok("Restart each browser where you want to use Skydive and approve the extension. If no prompt appears, open the store link below in that browser.".into())
}

#[test]
fn only_register_supported_keys_once() {
    assert_eq!(registrations(&["Brave", "Chrome", "Edge"]), [CHROME, EDGE]);
    assert_eq!(registrations(&["Brave"]), [CHROME]);
    assert_eq!(registrations(&["Edge"]), [EDGE]);
    assert!(registrations(&["Opera", "Vivaldi"]).is_empty());
    assert_eq!(EXTENSION_ID.len(), 32);
    assert!(EXTENSION_ID.bytes().all(|b| (b'a'..=b'p').contains(&b)));
}

fn register_host() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let manifest = crate::data_dir().join("browser-host.json");
    let host = serde_json::json!({
        "name":"dev.dollarakshay.skydive",
        "description":"Windows Skydive browser connection",
        "path":std::env::current_exe().map_err(|e| e.to_string())?,
        "type":"stdio",
        "allowed_origins":[format!("chrome-extension://{EXTENSION_ID}/")]
    });
    std::fs::create_dir_all(crate::data_dir()).map_err(|e| e.to_string())?;
    std::fs::write(&manifest, host.to_string()).map_err(|e| e.to_string())?;
    let reg = registry_exe()?;
    for key in [CHROME, EDGE, "Chromium"] {
        let status = std::process::Command::new(&reg)
            .args([
                "add",
                &format!(r"HKCU\Software\{key}\NativeMessagingHosts\dev.dollarakshay.skydive"),
                "/ve",
                "/t",
                "REG_SZ",
                "/d",
            ])
            .arg(&manifest)
            .arg("/f")
            .creation_flags(0x08000000)
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err(format!("Could not register the native host for {key}."));
        }
    }
    Ok(())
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
