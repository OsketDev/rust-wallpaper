use std::env;

use tauri::Manager;

#[cfg(target_os = "linux")]
use gtk::prelude::*;
#[cfg(target_os = "linux")]
use gtk_layer_shell::LayerShell;

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    unsafe { env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet])
        .setup(|app| {
            if let Some(window) = app.get_webview_window("main") {
                #[cfg(target_os = "linux")]
                {
                    // 1. Получаем окно (оно сейчас скрыто, visible: false)
                    let gtk_window = window.gtk_window().expect("GTK Window not found");

                    // 2. Превращаем в Layer Shell (пока никто не видит)
                    gtk_window.init_layer_shell();

                    // 3. Настраиваем слой
                    gtk_window.set_layer(gtk_layer_shell::Layer::Background);

                    // 4. Растягиваем
                    gtk_window.set_anchor(gtk_layer_shell::Edge::Left, true);
                    gtk_window.set_anchor(gtk_layer_shell::Edge::Right, true);
                    gtk_window.set_anchor(gtk_layer_shell::Edge::Top, true);
                    gtk_window.set_anchor(gtk_layer_shell::Edge::Bottom, true);

                    // 5. Зона
                    gtk_window.set_exclusive_zone(-1);

                    // 6. ВОТ ОНО: Теперь, когда это официально обои, мы показываем их.
                    // Используем метод Tauri для показа, он синхронизирует состояние.
                    window.show().unwrap();

                    println!("SOVIET WALLPAPER: SURFACE MAPPED SUCCESSFULLY");
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
