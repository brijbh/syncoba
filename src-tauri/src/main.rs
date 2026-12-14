#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod runtime;
use runtime::{Runtime, Snapshot};
use syncoba_engine::{Job, Journal, Progress};
use tauri::{menu::MenuBuilder, tray::TrayIconBuilder, Manager, State};

#[tauri::command]
async fn inspect(job: Job, state: State<'_, Runtime>) -> Result<Vec<Progress>, String> {
    let runtime = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || runtime.inspect(job))
        .await
        .map_err(|_| "SYS-01 Inspection interrupted")?
}
#[tauri::command]
fn start(job: Job, state: State<Runtime>) -> Result<(), String> {
    state.start(job)
}
#[tauri::command]
fn snapshot(state: State<Runtime>) -> Option<Snapshot> {
    state.snapshot()
}
#[tauri::command]
fn action(id: i64, index: usize, command: String, state: State<Runtime>) -> Result<(), String> {
    state.action(id, index, &command)
}
#[tauri::command]
fn history(state: State<Runtime>) -> Result<Vec<Snapshot>, String> {
    state.history()
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            app.manage(Runtime::new(Journal(dir.join("history.sqlite3"))));
            let menu = MenuBuilder::new(app)
                .text("open", "Show Syncoba")
                .text("quit", "Quit when idle")
                .build()?;
            let tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .menu(&menu)
                .tooltip("Syncoba")
                .on_menu_event(|app, event| {
                    let active = app
                        .state::<Runtime>()
                        .snapshot()
                        .is_some_and(|s| s.active.contains(&true));
                    if event.id.as_ref() == "quit" && !active {
                        app.exit(0)
                    } else if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.unminimize();
                        let _ = window.set_focus();
                    }
                })
                .build(app);
            // Without a working tray, keep the standard window close behavior.
            if tray.is_ok() {
                let window = app.get_webview_window("main").unwrap();
                let handle = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                        if handle
                            .state::<Runtime>()
                            .snapshot()
                            .is_some_and(|s| s.active.contains(&true))
                        {
                            api.prevent_close();
                            let _ = handle.hide();
                        }
                    }
                });
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            inspect, start, snapshot, action, history
        ])
        .run(tauri::generate_context!())
        .expect("SYS-01 Unable to launch Syncoba");
}
