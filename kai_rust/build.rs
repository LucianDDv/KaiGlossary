fn main() {
    println!("cargo:rerun-if-changed=app.res");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
        let res_path = std::path::Path::new(&manifest_dir).join("app.res");
        if res_path.is_file() {
            println!("cargo:rustc-link-arg-bin=kai_glossary={}", res_path.display());
        }
    }
}
