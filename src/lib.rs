pub mod game;
#[cfg(not(target_os = "android"))]
pub mod storage;
pub mod ui;

// Prevent MinGW `ld` from falling back to `--export-all-symbols` (which overflows
// the 65,535 PE export ordinal limit) when building `cdylib` on Windows GNU.
#[cfg(all(target_os = "windows", target_env = "gnu"))]
#[unsafe(no_mangle)]
pub extern "C" fn _minesweeper_rs_cdylib_stub() {}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );

    let native_options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };

    eframe::run_native(
        "Minesweeper RS",
        native_options,
        Box::new(|cc| Ok(Box::new(ui::MinesweeperApp::new(cc)))),
    )
    .expect("Failed to start Minesweeper RS on Android");
}
