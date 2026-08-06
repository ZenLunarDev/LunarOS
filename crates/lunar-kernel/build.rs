use std::env;
use std::process::Command;

fn main() {
    println!("cargo:rustc-linker=C:/msys64/ucrt64/bin/ld.exe");
    println!("cargo:rustc-link-arg=-Tlinker.ld");
    println!("cargo:rustc-link-arg=-no-pie");
}
