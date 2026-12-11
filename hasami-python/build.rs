fn main() {
    pyo3_build_config::add_extension_module_link_args();

    let licenses = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("licenses");
    std::fs::create_dir_all(&licenses).unwrap();
    for source in [
        "../LICENSE",
        "../LICENSE-APACHE-2.0",
        "../THIRD_PARTY_LICENSES.md",
        "../src/sentence/builtin_exceptions.NOTICE",
    ] {
        println!("cargo::rerun-if-changed={source}");
        let name = std::path::Path::new(source).file_name().unwrap();
        std::fs::copy(source, licenses.join(name)).expect("copy wheel license");
    }
}
