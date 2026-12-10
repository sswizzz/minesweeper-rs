#[cfg(not(target_os = "android"))]
pub mod desktop_app;
#[cfg(not(target_os = "android"))]
pub mod desktop_viewport;
pub mod i18n;
pub mod icons;
#[cfg(target_os = "android")]
pub mod mobile_app;
#[cfg(any(target_os = "android", test))]
pub mod mobile_viewport;
pub mod theme;

#[cfg(target_os = "android")]
pub use mobile_app::MinesweeperApp;
#[cfg(not(target_os = "android"))]
pub use desktop_app::MinesweeperApp;
