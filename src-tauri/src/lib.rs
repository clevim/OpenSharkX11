mod commands;
mod driver;
mod protocols;
mod state;
mod tray;

use state::ManagedState;
use tauri::{Listener, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            // RUST_LOG, se definido, manda; senão debug só em builds de desenvolvimento.
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
                if cfg!(debug_assertions) { "opensharkx11_lib=debug" } else { "opensharkx11_lib=info" }.into()
            }),
        )
        .init();

    tauri::Builder::default()
        // Precisa ser o primeiro plugin. Uma segunda instância brigaria pela interface USB.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(win) = app.get_webview_window("main") {
                let _ = win.show();
                let _ = win.set_focus();
            }
        }))
        .manage(ManagedState::new())
        .setup(|app| {
            tray::create_tray(app.handle())?;
            // Cabo/dongle removido: solta o driver morto em vez de esperar o próximo connect.
            let handle = app.handle().clone();
            app.listen_any("mouse:disconnected", move |_| {
                let handle = handle.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = commands::disconnect(handle.state(), handle.clone()).await;
                });
            });
            Ok(())
        })
        .on_window_event(|win, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = win.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::connect,
            commands::disconnect,
            commands::battery,
            commands::get_config,
            commands::apply_config,
            commands::reset_config,
            commands::profiles_list,
            commands::profiles_save,
            commands::profiles_load,
            commands::profiles_delete,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
