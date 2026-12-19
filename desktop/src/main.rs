#![windows_subsystem = "windows"]

#[cfg(feature = "portable")]
mod portable;

use std::sync::{Arc, Mutex};
use tauri::{Manager, State, menu::MenuBuilder, tray::TrayIconBuilder};
use tokio::task::AbortHandle;

// The tray menu and the window share this state. The task handle lets Stop
// cancel the running bridge while the UI stays responsive.
#[derive(Default)]
struct Server {
    task: Option<AbortHandle>,
    message: Arc<Mutex<String>>,
}

type Control = Mutex<Server>;

fn stop(server: &mut Server) {
    if let Some(t) = server.task.take() {
        t.abort()
    }
    server.message = Default::default();
}

#[tauri::command]
fn control(state: State<Control>, action: &str) -> Result<String, String> {
    let mut server = state.lock().unwrap();
    match action {
        "stop" => stop(&mut server),
        "start" if server.task.as_ref().is_none_or(|t| t.is_finished()) => {
            // Give each run its own status string. A previous task finishing late cannot
            // overwrite the new run’s status. The UI polls this value through control.
            let status = Arc::new(Mutex::new("Starting".to_string()));
            server.message = status.clone();
            server.task = Some(
                tauri::async_runtime::spawn(async move {
                    let ready = |url| *status.lock().unwrap() = url;
                    #[cfg(not(feature = "portable"))]
                    let result = windows_skydive::run(ready).await;
                    #[cfg(feature = "portable")]
                    let result = match portable::prepare() {
                        Ok(dir) => windows_skydive::run_with_runtime(dir, ready).await,
                        Err(error) => {
                            *status.lock().unwrap() = format!("HCU extraction failed: {error}");
                            return;
                        }
                    };
                    *status.lock().unwrap() = match result {
                        Err(e) => format!("{e:#}"),
                        Ok(()) => "Stopped".into(),
                    };
                })
                .inner()
                .abort_handle(),
            );
        }
        // Open the private YAML locally so its bearer token stays out of the web UI.
        "open_config" => {
            let file = windows_skydive::config_dir()
                .map_err(|e| e.to_string())?
                .join("windows_gui.yaml");
            if !file.is_file() {
                return Err("Start the server first.".into());
            }
            let root = std::env::var_os("SystemRoot").ok_or("Missing Windows directory")?;
            std::process::Command::new(
                std::path::PathBuf::from(root).join("System32\\notepad.exe"),
            )
            .arg(file)
            .spawn()
            .map_err(|e| e.to_string())?;
        }
        "status" | "start" => {}
        _ => return Err("Unknown action".into()),
    }

    let message = server.message.lock().unwrap().clone();
    Ok(if message.is_empty() {
        "Stopped".into()
    } else {
        message
    })
}

fn main() {
    let server = Server::default();

    #[cfg(feature = "portable")]
    {
        // Portable builds can extract and verify the bundled files without opening
        // the tray or starting the server. Packaging checks use --prepare-runtime.
        let prepared = portable::prepare();
        if std::env::args_os()
            .nth(1)
            .is_some_and(|a| a == "--prepare-runtime")
        {
            std::process::exit(if prepared.is_ok() { 0 } else { 1 });
        }
        if let Err(error) = prepared {
            *server.message.lock().unwrap() = format!("HCU extraction failed: {error}");
        }
    }

    tauri::Builder::default()
        .manage(Control::new(server))
        .invoke_handler(tauri::generate_handler![control])
        .setup(|app| {
            let menu = MenuBuilder::new(app)
                .text("show", "Open Windows Skydive")
                .text("stop", "Stop server")
                .separator()
                .text("exit", "Quit")
                .build()?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Windows Skydive")
                .menu(&menu)
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "stop" => stop(&mut app.state::<Control>().lock().unwrap()),
                    "exit" => {
                        stop(&mut app.state::<Control>().lock().unwrap());
                        app.exit(0)
                    }
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|w, e| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close();
                let _ = w.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("Windows GUI startup failed");
}
