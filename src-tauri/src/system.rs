use wipecheck_core::system::SystemInfo;

#[cfg(not(feature = "demo"))]
pub fn load_system() -> Result<SystemInfo, String> {
    wipecheck_core::system::read_system_info()
}

#[cfg(feature = "demo")]
pub fn load_system() -> Result<SystemInfo, String> {
    use std::fs;
    use std::path::Path;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).with_file_name(".sandbox");
    for folder in ["home", "remotes"].map(|name| root.join(name)) {
        if folder.exists() {
            fs::remove_dir_all(folder).map_err(|error| error.to_string())?;
        }
    }
    wipecheck_core::sandbox::create_sandbox(&root).map_err(|error| error.to_string())
}
