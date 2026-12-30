mod api;
mod config;
mod credentials;
mod launcher;
mod models;
mod rate_limit;
mod shortcut;
mod source;
mod updates;
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, Window, WindowEvent,
};
pub use updates::prepare_local_release;

fn is_shown(window: &Window) -> tauri::Result<bool> {
    Ok(window.is_visible()? && !window.is_minimized()?)
}

#[tauri::command]
fn window_visible(window: Window) -> Result<bool, String> {
    is_shown(&window).map_err(|_| "Window state unavailable".into())
}

fn publish(window: &Window) {
    if let Ok(shown) = is_shown(window) {
        let _ = window.emit("window-visibility", shown);
    }
}

fn show(app: &AppHandle) {
    if let Some(window) = app
        .get_webview_window("main")
        .map(|view| view.as_ref().window())
    {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        publish(&window);
    }
}

fn hide(window: &Window) {
    if window.hide().is_ok() {
        let _ = window.emit("window-visibility", false);
    }
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show(app)))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            window_visible,
            updates::check_updates,
            updates::install_update,
            shortcut::desktop_shortcut,
            config::preferences,
            config::save_preferences,
            credentials::has_key,
            credentials::disconnect,
            api::save_key,
            api::rate_state,
            api::test_connection,
            api::usage,
            api::tasks,
            api::check_cache,
            api::create_task,
            api::control_task,
            api::direct_link,
            api::open_in_player,
            api::send_to_aria2
        ])
        .setup(|app| {
            app.manage(config::Config::load(app.path().app_config_dir()?)?);
            app.manage(api::Api::new()?);
            app.manage(updates::Updates::new()?);
            let _ = credentials::finish_update();
            shortcut::first_run(app.handle());
            let open = MenuItem::with_id(app, "open", "Open", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &quit])?;
            let icon = app.default_window_icon().ok_or("Missing embedded icon")?;
            TrayIconBuilder::new()
                .icon(icon.clone())
                .tooltip("TorBox Desktop")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app = tray.app_handle();
                        if let Some(window) = app
                            .get_webview_window("main")
                            .map(|view| view.as_ref().window())
                        {
                            if is_shown(&window).unwrap_or(false) {
                                hide(&window);
                            } else {
                                show(app);
                            }
                        }
                    }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. } => {
                if window
                    .state::<config::Config>()
                    .settings
                    .lock()
                    .unwrap()
                    .exit_on_close
                {
                    window.app_handle().exit(0);
                    return;
                }
                api.prevent_close();
                hide(window);
            }
            WindowEvent::Resized(_) | WindowEvent::Focused(_) => publish(window),
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("Unable to run TorBox Desktop");
}
