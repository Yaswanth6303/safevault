#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let window = app.get_webview_window("main").unwrap();
            
            // This tells the Operating System to prevent screenshots and screen recordings!
            // If someone tries to record or screenshot the window, it will just show up as a black box.
            // (Note: This works flawlessly on Windows and macOS. Linux support depends on the specific display server like Wayland).
            let _ = window.set_content_protected(true);
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
