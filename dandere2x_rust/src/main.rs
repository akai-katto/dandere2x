// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let Err(error) = dandere2x_rust::run_from_args(&args) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
