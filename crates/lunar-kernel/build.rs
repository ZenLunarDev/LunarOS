use std::env;
use std::path::Path;

fn main() {
    println!("cargo:rustc-linker=C:/msys64/ucrt64/bin/ld.exe");
    println!("cargo:rustc-link-arg=-Tlinker.ld");
    println!("cargo:rustc-link-arg=-no-pie");

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let interrupt_stubs = Path::new(&manifest_dir).join("src/interrupt_stubs.S");

    cc::Build::new()
        .file(&interrupt_stubs)
        .compile("interrupt_stubs");
}
