/// Libraries of Windows come only from the folder of Windows. A portable program can lie next to anything.
const ONLY_FROM_SYSTEM: &str = "/DEPENDENTLOADFLAG:0x800";

fn main() {
    println!("cargo:rustc-link-arg-bins={ONLY_FROM_SYSTEM}");
    tauri_build::build();
}
