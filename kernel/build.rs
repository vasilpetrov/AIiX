use std::env;
use std::fs::File;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    
    let mut linker_script = File::create(out_dir.join("linker.ld")).unwrap();
    linker_script.write_all(include_bytes!("src/arch/aarch64/linker.ld")).unwrap();
    
    println!("cargo:rustc-link-search={}", out_dir.display());
    println!("cargo:rustc-link-arg=-Tlinker.ld");
    println!("cargo:rerun-if-changed=src/arch/aarch64/linker.ld");
    
    let target = env::var("TARGET").unwrap();
    if target.contains("aarch64") {
        println!("cargo:rustc-cfg=target_arch=\"aarch64\"");
    }
}