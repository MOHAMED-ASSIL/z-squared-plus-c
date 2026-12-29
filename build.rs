//! Rust's small Windows (GNU) toolchain lacks one system library, `imm32`, that the
//! window code needs. The `winapi` crate has it under another name, so link to that.

use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let var = |name| env::var(name).unwrap_or_default();
    if var("CARGO_CFG_TARGET_OS") == "windows" && var("CARGO_CFG_TARGET_ENV") == "gnu" {
        let folder = var("OUT_DIR");
        fs::write(format!("{folder}/libimm32.a"), "INPUT(-lwinapi_imm32)\n").unwrap();
        println!("cargo:rustc-link-search=native={folder}");
    }
}
