use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=assets/vendor");
    println!("cargo:rerun-if-changed=assets/icons/app.ico");

    generate_vendor_font_table();

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let icon_path = Path::new("assets/icons/app.ico");
        if icon_path.exists() {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/icons/app.ico");
            res.set("ProductName", "MD Reader");
            res.set(
                "FileDescription",
                "Lightweight Markdown Reader & PDF Exporter",
            );
            if let Err(err) = res.compile() {
                panic!("Failed to compile Windows resource icon: {err}");
            }
        }
    }
}

fn generate_vendor_font_table() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let fonts_dir = manifest_dir
        .join("assets")
        .join("vendor")
        .join("katex")
        .join("fonts");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest_path = out_dir.join("vendor_fonts.rs");

    if !fonts_dir.exists() {
        panic!(
            "Missing vendored KaTeX fonts at {}. Run `powershell -ExecutionPolicy Bypass -File scripts/fetch-vendor.ps1` first.",
            fonts_dir.display()
        );
    }

    let mut entries: Vec<PathBuf> = fs::read_dir(&fonts_dir)
        .expect("Failed to read vendored KaTeX fonts directory")
        .filter_map(|e| e.ok().map(|entry| entry.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("woff2"))
        .collect();
    entries.sort();

    let mut code = String::from(
        "pub fn get_katex_font(name: &str) -> Option<&'static [u8]> {\n    match name {\n",
    );
    for path in entries {
        let file_name = path.file_name().unwrap().to_str().unwrap();
        let abs_path = path.to_str().unwrap().replace('\\', "/");
        code.push_str(&format!(
            "        {file_name:?} => Some(include_bytes!({abs_path:?})),\n"
        ));
    }
    code.push_str("        _ => None,\n    }\n}\n");

    fs::write(dest_path, code).expect("Failed to write generated vendor_fonts.rs");
}
