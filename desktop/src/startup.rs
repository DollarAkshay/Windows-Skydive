use std::{os::windows::ffi::OsStrExt, path::Path, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS},
    System::Registry::*,
};

const RUN: *const u16 = windows_sys::w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
const NAME: *const u16 = windows_sys::w!("WindowsSkydive");

fn command(path: &Path) -> Vec<u16> {
    std::iter::once('"' as u16)
        .chain(path.as_os_str().encode_wide())
        .chain("\" --start-at-login\0".encode_utf16())
        .collect()
}

// Windows owns the sign-in setting. Compare the full path so a moved portable
// EXE can register its new location without a second setting in settings.json.
#[tauri::command]
pub fn start_at_login(enabled: Option<bool>) -> Result<bool, String> {
    let path = std::env::current_exe().map_err(|e| e.to_string())?;
    let cmd = command(&path);
    let result = unsafe {
        match enabled {
            Some(true) => {
                if cmd.len() > 260 {
                    return Err("Move Skydive to a shorter path to start it at sign-in.".into());
                }
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    RUN,
                    NAME,
                    REG_SZ,
                    cmd.as_ptr().cast(),
                    (cmd.len() * 2) as u32,
                )
            }
            Some(false) => RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME),
            None => {
                let mut value = [0u16; 260];
                let mut bytes = size_of_val(&value) as u32;
                let code = RegGetValueW(
                    HKEY_CURRENT_USER,
                    RUN,
                    NAME,
                    RRF_RT_REG_SZ,
                    null_mut(),
                    value.as_mut_ptr().cast(),
                    &mut bytes,
                );
                if code == ERROR_SUCCESS {
                    return Ok(value[..bytes as usize / 2] == cmd);
                }
                code
            }
        }
    };
    match result {
        ERROR_SUCCESS => Ok(enabled == Some(true)),
        ERROR_FILE_NOT_FOUND if enabled != Some(true) => Ok(false),
        code => Err(format!(
            "Cannot access Windows startup settings (error {code})."
        )),
    }
}

#[test]
fn login_command_quotes_the_portable_path() {
    let cmd = command(Path::new(r"D:\My Apps\Skydive Ω.exe"));
    assert_eq!(
        String::from_utf16(&cmd).unwrap(),
        "\"D:\\My Apps\\Skydive Ω.exe\" --start-at-login\0"
    );
}
