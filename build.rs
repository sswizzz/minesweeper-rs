fn main() {
    #[cfg(windows)]
    embed_windows_resources();
}

#[cfg(windows)]
fn embed_windows_resources() {
    use std::path::PathBuf;

    println!("cargo:rerun-if-changed=assets/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let out_dir = PathBuf::from(std::env::var("OUT_DIR").expect("OUT_DIR not set"));
    let icon_dest = out_dir.join("icon.ico");
    std::fs::copy("assets/icon.ico", &icon_dest).expect("failed to copy assets/icon.ico to OUT_DIR");

    let mut res = winresource::WindowsResource::new();
    res.set_icon(icon_dest.to_str().expect("non-UTF8 icon path"));
    res.set("ProductName", "Minesweeper RS");
    res.set("FileDescription", "Classic 3D-Bevel Minesweeper");

    // MinGW windres passes `-I$CARGO_MANIFEST_DIR` unquoted to cc1.exe, which breaks
    // when the workspace path contains spaces or non-ASCII characters. Point it to OUT_DIR.
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
        // SAFETY: build.rs is single-threaded here right before spawning windres.
        unsafe {
            std::env::set_var("CARGO_MANIFEST_DIR", &out_dir);
        }
    }

    res.compile().expect("failed to compile Windows resources");
}
