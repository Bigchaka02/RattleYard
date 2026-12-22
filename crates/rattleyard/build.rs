//! Puts the logo, version details and manifest inside `rattleyard.exe`, which
//! is where Windows looks for them (Start menu, taskbar, Explorer).

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/rattleyard.ico");
    println!("cargo:rerun-if-changed=assets/rattleyard.manifest");
    #[cfg(windows)]
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/rattleyard.ico")
            .set_manifest_file("assets/rattleyard.manifest")
            .set("ProductName", "RattleYard")
            .set("FileDescription", "RattleYard");
        // Without the Windows SDK the program still works, only plainer.
        if let Err(e) = res.compile() {
            println!("cargo:warning=building without an icon: {e}");
        }
    }
}
