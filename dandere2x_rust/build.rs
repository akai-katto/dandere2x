// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let headers = manifest.join("../dandere2x_cpp/frame/external_headers");
    let shim = manifest.join("src/stb_shim.c");

    cc::Build::new()
        .file(&shim)
        .include(&headers)
        .std("c11")
        .warnings(false)
        .extra_warnings(false)
        .compile("dandere2x_stb");

    println!("cargo:rerun-if-changed={}", shim.display());
    println!(
        "cargo:rerun-if-changed={}",
        headers.join("stb_image.h").display()
    );
    println!(
        "cargo:rerun-if-changed={}",
        headers.join("stb_image_write.h").display()
    );
}
