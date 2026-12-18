#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod card;
mod game;
mod ui;

use eframe::egui;
use ui::BlackjackApp;




fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1280.0, 720.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Blackjack",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(BlackjackApp::new()))
        }),
    )
}

