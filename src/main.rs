mod models;
mod services;
mod ipc;

slint::include_modules!();

use std::sync::{Arc, Mutex};
use services::database::DatabaseService;
use services::ollama::OllamaService;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let ui = AppWindow::new().expect("Failed to create window");

    // Initialize services
    let db = Arc::new(Mutex::new(DatabaseService::new().expect("Failed to init DB")));
    let ollama = Arc::new(OllamaService::new());

    // Register IPC callbacks
    ipc::chat::register_chat_callbacks(&ui, db, ollama);

    // Window controls
    let _ui_weak = ui.as_weak();
    ui.on_minimize(move || {
        // minimize not yet directly supported in slint 1.7 without platform API
        // TODO: Phase 1 placeholder
    });

    let _ui_weak2 = ui.as_weak();
    ui.on_maximize(move || {
        // TODO: Phase 1 placeholder
    });

    let ui_weak3 = ui.as_weak();
    ui.on_close_window(move || {
        if let Some(ui) = ui_weak3.upgrade() {
            ui.hide().unwrap();
            slint::quit_event_loop().unwrap();
        }
    });

    ui.run().unwrap();
}
