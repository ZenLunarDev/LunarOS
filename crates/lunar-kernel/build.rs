use std::env;
use std::path::Path;

fn main() {
    println!("cargo:rustc-linker=C:/msys64/ucrt64/bin/ld.exe");
    println!("cargo:rustc-link-arg=-Tlinker.ld");
    println!("cargo:rustc-link-arg=-no-pie");

    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let interrupt_stubs = Path::new(&manifest_dir).join("src/interrupt_stubs.S");

    let mut build = cc::Build::new();
    build.file(&interrupt_stubs);
    
    eprintln!("DEBUG: compiler = {:?}", build.get_compiler().path());
    eprintln!("DEBUG: args = {:?}", build.get_compiler().args());
    
    build.compile("interrupt_stubs");

    println!("cargo:rustc-link-lib=static=interrupt_stubs");
    eprintln!("DEBUG: build script finished, lib should be in out/ directory");
}
