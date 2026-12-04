// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::path::Path;

use crate::error::Result;
use crate::stb;

/// One RGB pixel. Channels stay `u8` until an evaluator reinterprets them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }

    /// Add a flat scalar and clamp each channel to \[0, 255\], matching `bound_color`.
    pub fn saturating_add_scalar(self, scalar: i32) -> Self {
        Self {
            r: (self.r as i32 + scalar).clamp(0, 255) as u8,
            g: (self.g as i32 + scalar).clamp(0, 255) as u8,
            b: (self.b as i32 + scalar).clamp(0, 255) as u8,
        }
    }
}

/// Owned RGB frame. Pixels are indexed `x + y * width`, the same order as stb.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    file_name: String,
    width: i32,
    height: i32,
    bpp: i32,
    pixels: Vec<Color>,
}

impl Frame {
    pub fn filled(width: i32, height: i32, color: Color) -> Self {
        let count = (width as usize) * (height as usize);
        Self {
            file_name: "runtime created image".to_string(),
            width,
            height,
            bpp: 3,
            pixels: vec![color; count],
        }
    }

    pub fn load(path: &Path) -> Result<Self> {
        Self::from_decoded(path, stb::load_image(path, None)?)
    }

    /// Decode `path`, JPEG-compress it at `quality`, and decode that JPEG.
    pub fn load_compressed(path: &Path, quality: i32) -> Result<Self> {
        Self::from_decoded(path, stb::load_image(path, Some(quality))?)
    }

    pub fn write_png(&self, path: &Path) -> Result<()> {
        let mut rgb = Vec::with_capacity(self.pixels.len() * 3);
        for pixel in &self.pixels {
            rgb.push(pixel.r);
            rgb.push(pixel.g);
            rgb.push(pixel.b);
        }
        let encoded = stb::encode_png(self.width, self.height, &rgb)?;
        std::fs::write(path, encoded)?;
        Ok(())
    }

    pub fn width(&self) -> i32 {
        self.width
    }

    pub fn height(&self) -> i32 {
        self.height
    }

    pub fn bpp(&self) -> i32 {
        self.bpp
    }

    /// `x > width` is outside, so a block that ends exactly on the edge is inside.
    pub fn is_out_of_bounds(&self, x: i32, y: i32) -> bool {
        x > self.width || y > self.height || x < 0 || y < 0
    }

    pub fn block_out_of_bounds(&self, x: i32, y: i32, block_size: i32) -> bool {
        self.is_out_of_bounds(x + block_size, y + block_size)
    }

    #[inline]
    pub fn get_color(&self, x: i32, y: i32) -> Color {
        self.pixels[self.index(x, y)]
    }

    #[inline]
    pub fn set_color(&mut self, x: i32, y: i32, color: Color) {
        let index = self.index(x, y);
        self.pixels[index] = color;
    }

    #[inline]
    fn index(&self, x: i32, y: i32) -> usize {
        (x + y * self.width) as usize
    }

    fn from_decoded(path: &Path, decoded: stb::DecodedImage) -> Result<Self> {
        let mut pixels = Vec::with_capacity(decoded.rgb.len() / 3);
        for pixel in decoded.rgb.chunks_exact(3) {
            pixels.push(Color {
                r: pixel[0],
                g: pixel[1],
                b: pixel[2],
            });
        }
        Ok(Self {
            file_name: path.display().to_string(),
            width: decoded.width,
            height: decoded.height,
            bpp: decoded.bpp,
            pixels,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch_dir() -> std::path::PathBuf {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("dandere2x_frame_{unique}"));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn round_trip_png_preserves_pixels() {
        let dir = scratch_dir();
        let mut frame = Frame::filled(2, 2, Color::new(0, 0, 0));
        frame.set_color(1, 0, Color::new(10, 20, 30));
        frame.set_color(0, 1, Color::new(200, 0, 255));
        let path = dir.join("sample.png");
        frame.write_png(&path).unwrap();

        let loaded = Frame::load(&path).unwrap();
        assert_eq!(loaded.width(), 2);
        assert_eq!(loaded.height(), 2);
        assert_eq!(loaded.bpp(), 3);
        assert_eq!(loaded.get_color(0, 0), Color::new(0, 0, 0));
        assert_eq!(loaded.get_color(1, 0), Color::new(10, 20, 30));
        assert_eq!(loaded.get_color(0, 1), Color::new(200, 0, 255));
        assert_eq!(loaded.get_color(1, 1), Color::new(0, 0, 0));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn jpeg_of_black_stays_black_and_edge_block_is_inside() {
        let dir = scratch_dir();
        let frame = Frame::filled(8, 8, Color::new(0, 0, 0));
        let path = dir.join("black.png");
        frame.write_png(&path).unwrap();
        let compressed = Frame::load_compressed(&path, 90).unwrap();
        assert!(
            compressed
                .pixels
                .iter()
                .all(|pixel| *pixel == Color::new(0, 0, 0))
        );
        assert!(!frame.block_out_of_bounds(4, 4, 4));
        assert!(frame.block_out_of_bounds(5, 0, 4));
        assert!(frame.is_out_of_bounds(-1, 0));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_file_uses_the_cpp_message() {
        let error = Frame::load(Path::new("does-not-exist.png")).unwrap_err();
        assert!(error.to_string().starts_with("failed to load image:"));
    }
}
