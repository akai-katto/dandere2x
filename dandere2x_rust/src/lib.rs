// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

mod block;
mod driver;
mod error;
mod evaluate;
mod fade;
mod frame;
mod log;
mod match_block;
mod predict;
mod publish;
mod stb;

pub use driver::driver_difference;
pub use error::{Error, Result};
pub use frame::{Color, Frame};

/// `dandere2x_rust <workspace> <frame_count> <block_size> <matcher> <evaluator> <quality> <bleed>`
pub fn run_from_args(args: &[String]) -> Result<()> {
    if args.len() < 8 {
        let argv0 = args.first().map(String::as_str).unwrap_or("dandere2x_rust");
        return Err(Error::new(format!(
            "usage: {argv0} <workspace> <frame_count> <block_size> <matcher> <evaluator> <quality> <bleed>"
        )));
    }

    let frame_count = parse_int(&args[2], "frame_count")?;
    let block_size = parse_int(&args[3], "block_size")?;
    let quality = parse_int(&args[6], "quality")?;
    let bleed = parse_int(&args[7], "bleed")?;
    driver_difference(
        std::path::Path::new(&args[1]),
        frame_count,
        block_size,
        quality,
        bleed,
        &args[4],
        &args[5],
    )
}

fn parse_int(text: &str, name: &str) -> Result<i32> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid_integer(name, text));
    }
    text.parse::<i32>().map_err(|_| invalid_integer(name, text))
}

fn invalid_integer(name: &str, text: &str) -> Error {
    Error::new(format!("invalid integer for {name}: {text}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_int_rejects_plus_and_trailing_junk() {
        assert_eq!(parse_int("12", "frame_count").unwrap(), 12);
        assert_eq!(parse_int("-3", "bleed").unwrap(), -3);
        assert!(parse_int("+1", "quality").is_err());
        assert!(parse_int("1.5", "block_size").is_err());
        assert!(parse_int("", "frame_count").is_err());
        assert!(parse_int("2147483648", "frame_count").is_err());
    }
}
