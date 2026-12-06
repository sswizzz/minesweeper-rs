#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([412.0, 892.0])
            .with_min_inner_size([320.0, 560.0])
            .with_title("Minesweeper RS (Mobile Preview)"),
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
