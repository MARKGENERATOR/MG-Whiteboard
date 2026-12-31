use std::{env, fs, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    println!("cargo:rerun-if-changed=assets/app.manifest");
    println!("cargo:rerun-if-env-changed=WINDRES");

    let target = env::var("TARGET").expect("Cargo must set TARGET");
    if !target.contains("windows") {
        return;
    }
    assert!(
        target == "x86_64-pc-windows-gnu",
        "Windows resource build supports x86_64-pc-windows-gnu (found {target})"
    );

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo must set OUT_DIR"));
    let version_parts = [
        env!("CARGO_PKG_VERSION_MAJOR"),
        env!("CARGO_PKG_VERSION_MINOR"),
        env!("CARGO_PKG_VERSION_PATCH"),
        "21",
    ];
    for part in version_parts {
        part.parse::<u16>().expect("version resource components must be u16");
    }
    let numeric_version = version_parts.join(",");
    let text_version = version_parts.join(".");
    let manifest = fs::read_to_string("assets/app.manifest").expect("read app.manifest");
    assert!(
        manifest.contains(&format!("version=\"{text_version}\"")),
        "app.manifest assembly version must match Cargo package version {text_version}"
    );

    // Stage exact assets with simple relative names so windres does not
    // misinterpret quoting/backslashes in arbitrary project or output paths.
    fs::copy("assets/app.ico", out_dir.join("app.ico")).expect("stage app.ico");
    fs::copy("assets/app.manifest", out_dir.join("app.manifest")).expect("stage app.manifest");

    // VERSIONINFO string values are encoded as UTF-16 by the resource compiler.
    // The language/1200 translation pairs the English-US strings with Unicode.
    let rc = format!(
        r#"LANGUAGE 0x09, 0x01
1 ICON "app.ico"
1 24 "app.manifest"

1 VERSIONINFO
FILEVERSION {numeric_version}
PRODUCTVERSION {numeric_version}
FILEFLAGSMASK 0x3F
FILEFLAGS 0
FILEOS 0x40004
FILETYPE 1
FILESUBTYPE 0
BEGIN
    BLOCK "StringFileInfo"
    BEGIN
        BLOCK "040904B0"
        BEGIN
            VALUE "CompanyName", "MARK GENERATOR\0"
            VALUE "FileDescription", "MG Whiteboard\0"
            VALUE "FileVersion", "{text_version}\0"
            VALUE "ProductName", "MG Whiteboard\0"
            VALUE "ProductVersion", "{text_version}\0"
        END
    END
    BLOCK "VarFileInfo"
    BEGIN
        VALUE "Translation", 0x0409, 1200
    END
END
"#,
    );
    fs::write(out_dir.join("app-resource.rc"), rc).expect("write Windows resource script");

    let object_path = out_dir.join("app-resource.o");
    let windres = env::var_os("WINDRES").unwrap_or_else(|| "x86_64-w64-mingw32-windres".into());
    // Do not let a stale object disguise a resource failure.
    if object_path.exists() {
        fs::remove_file(&object_path).expect("remove stale Windows resource object");
    }
    let output = Command::new(&windres)
        .current_dir(&out_dir)
        .args(["-i", "app-resource.rc", "-O", "coff", "-o", "app-resource.o"])
        .output()
        .unwrap_or_else(|err| panic!("cannot start Windows resource compiler {:?}: {err}", windres));
    assert!(
        output.status.success(),
        "Windows resource compiler {:?} failed ({}):\n{}\n{}",
        windres,
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let length = fs::metadata(&object_path)
        .expect("resource compiler did not produce app-resource.o")
        .len();
    assert!(length > 0, "resource compiler produced empty app-resource.o");
    println!("cargo:rustc-link-arg={}", object_path.display());
}
