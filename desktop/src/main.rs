#![windows_subsystem = "windows"]

#[cfg(feature = "portable")]
mod portable;

mod activity;
mod summary;
use activity::Log;
use serde_json::{Value, json};
use std::{
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
    time::Instant,
};
use tauri::{Manager, State, menu::MenuBuilder, tray::TrayIconBuilder};
use tokio::sync::oneshot;

#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
struct Settings {
    port: u16,
    retention: u16,
}

impl Settings {
    fn valid(&self) -> bool {
        self.port > 0 && (1..=3650).contains(&self.retention)
    }
}
struct Server {
    settings: Settings,
    path: PathBuf,
    phase: &'static str,
    endpoint: Option<String>,
    started: Option<Instant>,
    error: String,
    stop: Option<oneshot::Sender<()>>,
    log: Log,
}
type Control = Arc<Mutex<Server>>;

impl Server {
    fn stop(&mut self) {
        if let Some(tx) = self.stop.take() {
            self.phase = "Stopping";
            let _ = tx.send(());
        }
    }
    fn active(&self) -> bool {
        matches!(self.phase, "Running" | "Starting" | "Stopping")
    }
    fn status(&self) -> Value {
        let progress = self.log.progress.lock().unwrap();
        json!({"phase":self.phase,"endpoint":self.endpoint,"seconds":self.started.map(|t|t.elapsed().as_secs()),"error":self.error,"settings":self.settings,"version":env!("CARGO_PKG_VERSION"),"revision":progress.revision,"logError":progress.failed})
    }
}

#[cfg(not(feature = "portable"))]
fn runtime() -> std::io::Result<PathBuf> {
    Ok(std::env::current_exe()?.parent().unwrap().join("bin"))
}

async fn run(state: Control, port: u16, log: Log) -> Result<(), String> {
    #[cfg(feature = "portable")]
    let dir = portable::prepare();
    #[cfg(not(feature = "portable"))]
    let dir = runtime();
    let dir = dir.map_err(|_| "Cannot prepare the HCU runtime.")?;
    let ready = |url| {
        let mut server = state.lock().unwrap();
        if server.phase == "Starting" {
            server.phase = "Running";
            server.started = Some(Instant::now());
            server.endpoint = Some(url);
            log.append(
                "System",
                &format!("Server started · Port {port}"),
                "OK",
                None,
            );
        }
    };
    match windows_skydive::serve_desktop(dir, port, ready, |p, r, t| summary::record(&log, p, r, t))
        .await
    {
        Ok(()) => Ok(()),
        Err(e) => {
            let message = e.to_string();
            if message == "Stopped by Escape" {
                return Ok(());
            }
            Err(if message.starts_with("Port ") {
                format!(
                    "Port {port} unavailable. Stop the other server or change the port in Settings."
                )
            } else if message.contains("Tailscale") {
                "Check that Tailscale is installed and connected.".into()
            } else if message.starts_with("Missing ") {
                "HCU runtime files are missing. Check the installation.".into()
            } else if message.starts_with("HCU timeout") {
                "HCU timed out. Check desktop state before retrying.".into()
            } else if message == "HCU exited" {
                "HCU exited unexpectedly.".into()
            } else {
                "Server error. Check the HCU runtime and local configuration.".into()
            })
        }
    }
}

#[tauri::command]
fn control(
    state: State<Control>,
    action: &str,
    settings: Option<Settings>,
) -> Result<Value, String> {
    let mut server = state.lock().unwrap();
    match action {
        "start" if !server.active() => {
            let (tx, rx) = oneshot::channel();
            server.stop = Some(tx);
            server.phase = "Starting";
            server.error.clear();
            let port = server.settings.port;
            let shared = state.inner().clone();
            let log = server.log.clone();
            tauri::async_runtime::spawn(async move {
                let result = tokio::select! {
                    biased;
                    _=rx=>Ok(()),
                    res=run(shared.clone(),port,log.clone())=>res,
                };
                let mut server = shared.lock().unwrap();
                server.stop = None;
                server.started = None;
                server.endpoint = None;
                match result {
                    Ok(()) => {
                        server.phase = "Stopped";
                        log.append("System", "Server stopped", "OK", None);
                    }
                    Err(message) => {
                        server.phase = "Error";
                        server.error = message;
                        log.append("System", "Server error", "Failed", None);
                    }
                }
            });
        }
        "save" => {
            let next = settings
                .filter(Settings::valid)
                .ok_or("Invalid port or retention period.")?;
            if server.active() && next.port != server.settings.port {
                return Err("Stop the server before changing the port.".into());
            }
            let tmp = server.path.with_extension("tmp");
            fs::create_dir_all(server.path.parent().unwrap())
                .and_then(|_| fs::write(&tmp, serde_json::to_vec(&next)?))
                .and_then(|_| fs::rename(tmp, &server.path))
                .map_err(|_| "Cannot save settings.")?;
            server.settings = next;
            server.log.retain(next.retention);
        }
        "stop" => server.stop(),
        "status" | "start" => {}
        _ => return Err("Unknown action".into()),
    }
    Ok(server.status())
}

#[tauri::command]
async fn history(
    state: State<'_, Control>,
    filter: activity::Filter,
) -> Result<Vec<Value>, String> {
    let log = state.lock().unwrap().log.clone();
    tauri::async_runtime::spawn_blocking(move || log.read(filter))
        .await
        .map_err(|_| "Log reader stopped.")?
        .map_err(|_| "Cannot read activity logs.".into())
}

#[tauri::command]
fn clear_logs(state: State<Control>) -> Result<(), String> {
    let log = state.lock().unwrap().log.clone();
    log.clear()
}

#[tauri::command]
fn open_logs() -> Result<(), String> {
    std::process::Command::new("explorer.exe")
        .arg(data_dir().join("logs"))
        .spawn()
        .map(|_| ())
        .map_err(|_| "Cannot open logs folder.".into())
}

fn data_dir() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA missing"))
        .join("Windows-Skydive")
}

fn main() {
    let path = data_dir().join("settings.json");
    let mut error = String::new();
    let settings = match fs::read(&path) {
        Ok(bytes) => serde_json::from_slice::<Settings>(&bytes)
            .ok()
            .filter(Settings::valid),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Some(Settings {
            port: windows_skydive::PORT,
            retention: 30,
        }),
        _ => None,
    }
    .unwrap_or_else(|| {
        error = "Cannot read settings. Review defaults in Settings.".into();
        Settings {
            port: windows_skydive::PORT,
            retention: 30,
        }
    });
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
        if prepared.is_err() {
            error = "HCU extraction failed.".into();
        }
    }

    let server = Server {
        settings,
        path,
        phase: if error.is_empty() { "Stopped" } else { "Error" },
        error,
        started: None,
        endpoint: None,
        stop: None,
        log: Log::new(data_dir().join("logs"), settings.retention),
    };
    tauri::Builder::default()
        .manage(Control::new(Mutex::new(server)))
        .invoke_handler(tauri::generate_handler![
            control, history, clear_logs, open_logs
        ])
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
                    "stop" => app.state::<Control>().lock().unwrap().stop(),
                    "exit" => {
                        app.state::<Control>().lock().unwrap().stop();
                        let log = app.state::<Control>().lock().unwrap().log.clone();
                        log.append("System", "Application quit", "OK", None);
                        log.flush();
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
#[test]
fn settings_limits() {
    for (port, retention, valid) in [
        (0, 30, false),
        (1, 1, true),
        (65535, 3650, true),
        (8766, 0, false),
        (8766, 3651, false),
    ] {
        assert_eq!(Settings { port, retention }.valid(), valid);
    }
}
