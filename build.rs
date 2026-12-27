use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    println!("cargo:rerun-if-changed=uprun-icon.ico");
    println!("cargo:rerun-if-env-changed=CARGO_PKG_VERSION");

    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let version = env::var("CARGO_PKG_VERSION").unwrap();
    let mut parts = version.split('.').map(|part| {
        part.split('-')
            .next()
            .unwrap_or("0")
            .parse::<u32>()
            .unwrap_or(0)
    });
    let major = parts.next().unwrap_or(0);
    let minor = parts.next().unwrap_or(0);
    let patch = parts.next().unwrap_or(0);
    let file_version = format!("{major},{minor},{patch},0");
    let icon = manifest
        .join("uprun-icon.ico")
        .display()
        .to_string()
        .replace('\\', "\\\\");
    let script = out.join("uprun.rc");
    let resource = out.join("uprun.res");
    let script_text = format!(
        r#"1 ICON "{icon}"
1 VERSIONINFO
FILEVERSION {file_version}
PRODUCTVERSION {file_version}
FILEFLAGSMASK 0x3fL
FILEFLAGS 0x0L
FILEOS 0x40004L
FILETYPE 0x1L
FILESUBTYPE 0x0L
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904b0"
        BEGIN
            VALUE "CompanyName", "Ryne"
            VALUE "FileDescription", "UpRun"
            VALUE "FileVersion", "{version}"
            VALUE "InternalName", "uprun"
            VALUE "LegalCopyright", "Copyright (c) 2026 Ryne"
            VALUE "OriginalFilename", "UpRun.exe"
            VALUE "ProductName", "UpRun"
            VALUE "ProductVersion", "{version}"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x409, 1200
    END
END
"#
    );
    fs::write(&script, script_text).unwrap();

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
