// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::ffi::{c_int, c_uchar};
use std::path::Path;

use crate::error::{Error, Result};

unsafe extern "C" {
    fn d2x_load_memory(
        bytes: *const c_uchar,
        len: c_int,
        jpeg_quality: c_int,
        do_jpeg: c_int,
        w: *mut c_int,
        h: *mut c_int,
        bpp: *mut c_int,
    ) -> *mut c_uchar;

    fn d2x_free(pixels: *mut c_uchar);

    fn d2x_encode_png(w: c_int, h: c_int, rgb: *const c_uchar, out_len: *mut c_int)
    -> *mut c_uchar;

    fn d2x_free_encoded(bytes: *mut c_uchar);
}

struct OwnedPixels(*mut c_uchar);

impl Drop for OwnedPixels {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { d2x_free(self.0) }
        }
    }
}

struct OwnedEncoded(*mut c_uchar);

impl Drop for OwnedEncoded {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { d2x_free_encoded(self.0) }
        }
    }
}

pub struct DecodedImage {
    pub width: i32,
    pub height: i32,
    pub bpp: i32,
    pub rgb: Vec<u8>,
}

pub fn load_image(path: &Path, jpeg_quality: Option<i32>) -> Result<DecodedImage> {
    let bytes = std::fs::read(path).map_err(|_| load_error(path))?;
    if bytes.len() > i32::MAX as usize {
        return Err(load_error(path));
    }

    let mut width = 0;
    let mut height = 0;
    let mut bpp = 0;
    let (quality, do_jpeg) = match jpeg_quality {
        Some(quality) => (quality, 1),
        None => (0, 0),
    };

    let raw = unsafe {
        d2x_load_memory(
            bytes.as_ptr(),
            bytes.len() as c_int,
            quality,
            do_jpeg,
            &mut width,
            &mut height,
            &mut bpp,
        )
    };
    if raw.is_null() || width < 0 || height < 0 {
        return Err(load_error(path));
    }
    let owned = OwnedPixels(raw);
    let count = (width as usize)
        .checked_mul(height as usize)
        .ok_or_else(|| load_error(path))?;
    let rgb = unsafe { std::slice::from_raw_parts(owned.0, count * 3) };

    Ok(DecodedImage {
        width,
        height,
        bpp,
        rgb: rgb.to_vec(),
    })
}

pub fn encode_png(width: i32, height: i32, rgb: &[u8]) -> Result<Vec<u8>> {
    let mut length = 0;
    let raw = unsafe { d2x_encode_png(width, height, rgb.as_ptr(), &mut length) };
    if raw.is_null() || length < 0 {
        return Err(Error::new("failed to encode png"));
    }
    let owned = OwnedEncoded(raw);
    let bytes = unsafe { std::slice::from_raw_parts(owned.0, length as usize) };
    Ok(bytes.to_vec())
}

fn load_error(path: &Path) -> Error {
    Error::new(format!("failed to load image: {}", path.display()))
}
