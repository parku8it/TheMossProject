use std::{env, fs, path::PathBuf};

fn main() {
    // Keep the build stamp inside Cargo's OUT_DIR so building never dirties
    // the working tree (the old version wrote a `BUILD` file into the repo root).
    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR is not set"));
    let stamp_path = out_dir.join("BUILD");
    let build = if stamp_path.exists() {
        let s = fs::read_to_string(&stamp_path).unwrap_or_default();
        s.trim().parse::<u64>().unwrap_or(0) + 1
    } else {
        1
    };
    fs::write(&stamp_path, build.to_string()).expect("failed to write BUILD stamp");
    println!("cargo:rustc-env=BUILD_NUMBER={build}");
    println!("cargo:rerun-if-changed=build.rs");
}
