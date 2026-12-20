use std::os::windows::ffi::{OsStrExt, OsStringExt};
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0},
    System::{
        SystemInformation::GetSystemDirectoryW,
        Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject},
    },
    UI::Shell::{SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW},
};

#[tauri::command]
pub fn chrome_extension_id() -> Option<&'static str> {
    option_env!("SKYDIVE_CHROME_EXTENSION_ID").filter(|id| !id.is_empty())
}

fn registration_args(id: &str) -> Result<String, String> {
    if id.len() != 32 || !id.bytes().all(|b| (b'a'..=b'p').contains(&b)) {
        return Err("Invalid Chrome Web Store ID in this build.".into());
    }
    Ok(format!(
        r"add HKLM\Software\Google\Chrome\Extensions\{id} /v update_url /t REG_SZ /d https://clients2.google.com/service/update2/crx /reg:32 /f"
    ))
}

fn registry_exe() -> Result<std::path::PathBuf, String> {
    let mut path = [0u16; 260];
    let len = unsafe { GetSystemDirectoryW(path.as_mut_ptr(), path.len() as u32) } as usize;
    if len == 0 || len >= path.len() {
        return Err("Cannot locate the Windows system directory.".into());
    }
    Ok(std::path::PathBuf::from(std::ffi::OsString::from_wide(&path[..len])).join("reg.exe"))
}

#[tauri::command]
pub async fn register_chrome_extension() -> Result<(), String> {
    let id = chrome_extension_id().ok_or("No Chrome Web Store ID in this build.")?;
    let args = registration_args(id)?;
    tauri::async_runtime::spawn_blocking(move || {
        let path: Vec<_> = registry_exe()?
            .as_os_str()
            .encode_wide()
            .chain([0])
            .collect();
        let parameters: Vec<_> = args.encode_utf16().chain([0]).collect();
        // Elevate only the fixed registry command. Skydive keeps its normal privileges.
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
                return Err(std::io::Error::last_os_error().to_string());
            }
            let mut code = 1;
            let success = WaitForSingleObject(info.hProcess, INFINITE) == WAIT_OBJECT_0
                && GetExitCodeProcess(info.hProcess, &mut code) != 0
                && code == 0;
            CloseHandle(info.hProcess);
            if !success {
                return Err("Windows could not register the Chrome extension.".into());
            }
        }
        Ok(())
    })
    .await
    .map_err(|_| "Chrome registration task stopped.")?
}

#[test]
fn chrome_registration_uses_only_store_ids() {
    let id = "abcdefghijklmnopabcdefghijklmnop";
    assert_eq!(
        registration_args(id).unwrap(),
        format!(
            r"add HKLM\Software\Google\Chrome\Extensions\{id} /v update_url /t REG_SZ /d https://clients2.google.com/service/update2/crx /reg:32 /f"
        )
    );
    for invalid in [
        "",
        "abc",
        "abcdefghijklmnopabcdefghijklmnox",
        "abcdefghijklmnopabcdefghijk /f  ",
    ] {
        assert!(registration_args(invalid).is_err());
    }
}

#[tauri::command]
pub fn connect_chrome() -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let id = chrome_extension_id().ok_or("Missing Chrome Web Store ID.")?;
    registration_args(id)?;
    let manifest = crate::data_dir().join("browser-host.json");
    let host = serde_json::json!({
        "name":"dev.dollarakshay.skydive",
        "description":"Windows Skydive browser connection",
        "path":std::env::current_exe().map_err(|e| e.to_string())?,
        "type":"stdio",
        "allowed_origins":[format!("chrome-extension://{id}/")]
    });
    std::fs::create_dir_all(crate::data_dir()).map_err(|e| e.to_string())?;
    std::fs::write(&manifest, host.to_string()).map_err(|e| e.to_string())?;
    let status = std::process::Command::new(registry_exe()?)
        .args([
            "add",
            r"HKCU\Software\Google\Chrome\NativeMessagingHosts\dev.dollarakshay.skydive",
            "/ve",
            "/t",
            "REG_SZ",
            "/d",
        ])
        .arg(manifest)
        .arg("/f")
        .creation_flags(0x08000000)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        return Err("Could not register the browser connection.".into());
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
    let Some(id) = chrome_extension_id() else {
        return true;
    };
    if origin != std::ffi::OsString::from(format!("chrome-extension://{id}/")) {
        return true;
    }
    let Ok(dir) = windows_skydive::config_dir() else {
        return true;
    };
    let Ok(name) = std::fs::read_to_string(dir.join("browser.pipe")) else {
        return true;
    };
    let Some(key) = name.strip_prefix(r"\\.\pipe\skydive-") else {
        return true;
    };
    if key.len() != 32 || !key.bytes().all(|b| b.is_ascii_hexdigit()) {
        return true;
    }
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_io()
        .build()
        .unwrap();
    runtime.block_on(async {
        let Ok(pipe) = tokio::net::windows::named_pipe::ClientOptions::new().open(name) else {
            return;
        };
        let (mut reader, mut writer) = tokio::io::split(pipe);
        let mut input = tokio::io::stdin();
        let mut output = tokio::io::stdout();
        tokio::select! {
            _ = tokio::io::copy(&mut input, &mut writer) => {},
            _ = tokio::io::copy(&mut reader, &mut output) => {},
        }
    });
    // A blocked stdin read must not delay exit when the server closes.
    runtime.shutdown_background();
    true
}
