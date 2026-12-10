#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result {
    let initial_size = minesweeper_rs::ui::MinesweeperApp::window_size_for(
        minesweeper_rs::game::Difficulty::Easy,
    );

    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size(initial_size)
        .with_min_inner_size([320.0, 420.0])
        .with_title("Minesweeper RS");

    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")) {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Minesweeper RS",
        options,
        Box::new(|cc| Ok(Box::new(minesweeper_rs::ui::MinesweeperApp::new(cc)))),
    )
}

#[cfg(target_os = "android")]
fn main() {}
