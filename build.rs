// Puts each game's icon into its Windows .exe (needs windres; skipped when it is not there).
use std::{env, path::Path, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=build.rs");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") || env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("gnu") {
        return;
    }
    let out = env::var("OUT_DIR").unwrap();
    for (bin, ico) in [("SevenFlowers3D", "flower")] {
        let rc = format!("{out}/{ico}.rc");
        let obj = format!("{out}/{ico}.o");
        std::fs::write(&rc, format!("1 ICON \"assets/{ico}.ico\"\n")).unwrap();
        for tool in ["x86_64-w64-mingw32-windres", "windres"] {
            if Command::new(tool).args([&rc, "-O", "coff", "-o", &obj]).status().map(|s| s.success()).unwrap_or(false) && Path::new(&obj).exists() {
                println!("cargo:rustc-link-arg-bin={bin}={obj}");
                break;
            }
        }
    }
}
