use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    println!("cargo:rerun-if-changed=uprun-icon.ico");

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let icon = manifest
        .join("uprun-icon.ico")
        .display()
        .to_string()
        .replace('\\', "\\\\");
    let script = out.join("uprun.rc");
    let resource = out.join("uprun.res");
    fs::write(&script, format!("1 ICON \"{}\"\n", icon)).unwrap();

    let compiler = env::var("RC").unwrap_or_else(|_| {
        if env::var("HOST").unwrap_or_default().contains("windows") {
            "rc.exe".into()
        } else {
            "llvm-rc".into()
        }
    });

    let status = Command::new(compiler)
        .arg("/fo")
        .arg("uprun.res")
        .arg("uprun.rc")
        .current_dir(&out)
        .status()
        .unwrap();
    assert!(status.success(), "failed to compile the Windows icon resource");

    println!("cargo:rustc-link-arg={}", resource.display());
}
