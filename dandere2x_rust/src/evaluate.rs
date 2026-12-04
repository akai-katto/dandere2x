// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use crate::error::{Error, Result};
use crate::frame::{Color, Frame};

/// A block is kept when it is no worse than the next frame compared with its JPEG copy.
pub trait Evaluate {
    fn accepts(
        &self,
        current: &Frame,
        next: &Frame,
        compressed: &Frame,
        current_x: i32,
        current_y: i32,
        next_x: i32,
        next_y: i32,
        block_size: i32,
    ) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Evaluator {
    Mse,
    Ssim,
}

impl Evaluator {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "mse" => Ok(Self::Mse),
            "ssim" => Ok(Self::Ssim),
            _ => Err(Error::new("no valid evaluator selected")),
        }
    }
}

impl Evaluate for Evaluator {
    fn accepts(
        &self,
        current: &Frame,
        next: &Frame,
        compressed: &Frame,
        current_x: i32,
        current_y: i32,
        next_x: i32,
        next_y: i32,
        block_size: i32,
    ) -> bool {
        // Both coordinate pairs are checked against the current frame, as in C++.
        if current.block_out_of_bounds(current_x, current_y, block_size)
            || current.block_out_of_bounds(next_x, next_y, block_size)
        {
            return false;
        }

        match self {
            Self::Mse => mse_accepts(
                current, next, compressed, current_x, current_y, next_x, next_y, block_size,
            ),
            Self::Ssim => ssim_accepts(
                current, next, compressed, current_x, current_y, next_x, next_y, block_size,
            ),
        }
    }
}

pub fn psnr_two_frames(current: &Frame, next: &Frame) -> f64 {
    let mut sum = 0.0;
    for x in 0..current.width() {
        for y in 0..current.height() {
            sum += square(current.get_color(x, y), next.get_color(x, y)) as f64;
        }
    }
    sum /= (next.height() * next.width()) as f64;
    20.0 * 255.0_f64.log10() - 10.0 * sum.log10()
}

fn square(color_a: Color, color_b: Color) -> i32 {
    let r = color_b.r as i32 - color_a.r as i32;
    let g = color_b.g as i32 - color_a.g as i32;
    let b = color_b.b as i32 - color_a.b as i32;
    r * r + g * g + b * b
}

fn mse_accepts(
    current: &Frame,
    next: &Frame,
    compressed: &Frame,
    current_x: i32,
    current_y: i32,
    next_x: i32,
    next_y: i32,
    block_size: i32,
) -> bool {
    // C++ passes the frames in reverse of the parameter names and still compares
    // "next versus current" against "next versus its JPEG copy".
    let between = compute_mse(
        next, current, current_x, current_y, next_x, next_y, block_size,
    );
    let compression = compute_mse(next, compressed, next_x, next_y, next_x, next_y, block_size);
    between <= compression
}

pub fn compute_mse(
    image_a: &Frame,
    image_b: &Frame,
    image_a_x: i32,
    image_a_y: i32,
    image_b_x: i32,
    image_b_y: i32,
    block_size: i32,
) -> f64 {
    if image_a.block_out_of_bounds(image_a_x, image_a_y, block_size)
        || image_b.block_out_of_bounds(image_b_x, image_b_y, block_size)
    {
        return 9999.0;
    }

    let mut sum = 0.0;
    for x in 0..block_size {
        for y in 0..block_size {
            sum += square(
                image_a.get_color(image_a_x + x, image_a_y + y),
                image_b.get_color(image_b_x + x, image_b_y + y),
            ) as f64;
        }
    }
    sum / (block_size * block_size) as f64
}

fn ssim_accepts(
    current: &Frame,
    next: &Frame,
    compressed: &Frame,
    current_x: i32,
    current_y: i32,
    next_x: i32,
    next_y: i32,
    block_size: i32,
) -> bool {
    let between = compute_ssim(
        next, current, current_x, current_y, next_x, next_y, block_size,
    );
    let compression = compute_ssim(next, compressed, next_x, next_y, next_x, next_y, block_size);
    between >= compression
}

pub fn compute_ssim(
    image_a: &Frame,
    image_b: &Frame,
    image_a_x: i32,
    image_a_y: i32,
    image_b_x: i32,
    image_b_y: i32,
    block_size: i32,
) -> f64 {
    if image_a.block_out_of_bounds(image_a_x, image_a_y, block_size)
        || image_b.block_out_of_bounds(image_b_x, image_b_y, block_size)
    {
        return -1.0;
    }

    let red = compute_ssim_color(
        image_a,
        image_b,
        image_a_x,
        image_a_y,
        image_b_x,
        image_b_y,
        block_size,
        Channel::Red,
    );
    let green = compute_ssim_color(
        image_a,
        image_b,
        image_a_x,
        image_a_y,
        image_b_x,
        image_b_y,
        block_size,
        Channel::Green,
    );
    let blue = compute_ssim_color(
        image_a,
        image_b,
        image_a_x,
        image_a_y,
        image_b_x,
        image_b_y,
        block_size,
        Channel::Blue,
    );
    (red + green + blue) / 3.0
}

#[derive(Clone, Copy)]
enum Channel {
    Red,
    Green,
    Blue,
}

fn compute_ssim_color(
    image_a: &Frame,
    image_b: &Frame,
    image_a_x: i32,
    image_a_y: i32,
    image_b_x: i32,
    image_b_y: i32,
    block_size: i32,
    channel: Channel,
) -> f64 {
    let mean_x = average_channel(image_a, image_a_x, image_a_y, block_size, channel);
    let mean_y = average_channel(image_b, image_b_x, image_b_y, block_size, channel);

    let mut covariance = 0.0;
    let mut variance_x = 0.0;
    let mut variance_y = 0.0;
    let mut mse = 0.0;

    for x in 0..block_size {
        for y in 0..block_size {
            let sample_a =
                channel_as_signed(image_a.get_color(image_a_x + x, image_a_y + y), channel);
            let sample_b =
                channel_as_signed(image_b.get_color(image_b_x + x, image_b_y + y), channel);
            // C++ reads image B's covariance sample with image A's y.
            let sample_b_covariance =
                channel_as_signed(image_b.get_color(image_b_x + x, image_a_y + y), channel);

            variance_x += (sample_a - mean_x).powf(2.0);
            variance_y += (sample_b - mean_y).powf(2.0);
            covariance += (sample_a - mean_x) * (sample_b_covariance - mean_y);
            mse += (sample_a - sample_b).powf(2.0);
        }
    }

    let pixels = (block_size * block_size) as f64;
    variance_x /= pixels;
    variance_y /= pixels;
    covariance /= pixels;

    let c1 = (0.01_f64 * 255.0).powf(2.0);
    let c2 = (0.03_f64 * 255.0).powf(2.0);
    let numerator = (2.0 * mean_x * mean_y + c1) * (2.0 * covariance + c2);
    let denominator = (mean_x.powf(2.0) + mean_y.powf(2.0) + c1) * (variance_x + variance_y + c2);
    let ssim = numerator / denominator;

    let d1 = (0.01_f64 * (255.0 * 255.0)).powf(2.0);
    let d2 = (0.03_f64 * (255.0 * 255.0)).powf(2.0);
    let inverse_mse = (1.0 + d1) / (mse + d2);
    ssim * inverse_mse
}

fn average_channel(
    image: &Frame,
    start_x: i32,
    start_y: i32,
    block_size: i32,
    channel: Channel,
) -> f64 {
    let mut sum = 0.0;
    for x in 0..block_size {
        for y in 0..block_size {
            sum += channel_as_signed(image.get_color(start_x + x, start_y + y), channel);
        }
    }
    sum / (block_size * block_size) as f64
}

/// `char` is signed in the C++ build, so channels 128..255 become negative.
fn channel_as_signed(color: Color, channel: Channel) -> f64 {
    let value = match channel {
        Channel::Red => color.r,
        Channel::Green => color.g,
        Channel::Blue => color.b,
    };
    value as i8 as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frame::{Color, Frame};

    #[test]
    fn mse_is_mean_channel_square() {
        let mut image_a = Frame::filled(2, 2, Color::new(0, 0, 0));
        let mut image_b = Frame::filled(2, 2, Color::new(0, 0, 0));
        for x in 0..2 {
            for y in 0..2 {
                image_a.set_color(x, y, Color::new(0, 0, 0));
                image_b.set_color(x, y, Color::new(1, 0, 0));
            }
        }
        assert_eq!(square(Color::new(0, 0, 0), Color::new(1, 2, 2)), 1 + 4 + 4);
        assert_eq!(compute_mse(&image_a, &image_b, 0, 0, 0, 0, 2), 1.0);
        assert_eq!(compute_mse(&image_a, &image_b, 2, 0, 0, 0, 2), 9999.0);
    }

    #[test]
    fn identical_frames_have_infinite_psnr_and_a_difference_is_below_ten() {
        let black = Frame::filled(4, 4, Color::new(0, 0, 0));
        let white = Frame::filled(4, 4, Color::new(255, 255, 255));
        assert!(psnr_two_frames(&black, &black).is_infinite());
        assert!(psnr_two_frames(&black, &white) < 10.0);
    }

    #[test]
    fn mse_keeps_a_block_only_when_it_beats_the_jpeg_copy() {
        let current = Frame::filled(4, 4, Color::new(0, 0, 0));
        let next = Frame::filled(4, 4, Color::new(0, 0, 0));
        let compressed = Frame::filled(4, 4, Color::new(5, 5, 5));
        assert!(Evaluator::Mse.accepts(&current, &next, &compressed, 0, 0, 0, 0, 4));

        let drifted = Frame::filled(4, 4, Color::new(40, 40, 40));
        assert!(!Evaluator::Mse.accepts(&drifted, &next, &next, 0, 0, 0, 0, 4));
    }

    #[test]
    fn ssim_uses_signed_channels() {
        let bright = Frame::filled(1, 1, Color::new(200, 200, 200));
        let mid = Frame::filled(1, 1, Color::new(100, 100, 100));
        let signed = compute_ssim(&bright, &mid, 0, 0, 0, 0, 1);
        assert!((signed - -0.09403244987101658).abs() < 1e-12);
        assert!((signed - 0.08865900821143853).abs() > 1e-3);
    }

    #[test]
    fn ssim_covariance_reads_image_b_with_image_a_y() {
        let mut image = Frame::filled(2, 4, Color::new(0, 0, 0));
        let rows = [[10u8, 20], [30, 40], [200, 210], [50, 60]];
        for (y, row) in rows.iter().enumerate() {
            for (x, value) in row.iter().enumerate() {
                image.set_color(x as i32, y as i32, Color::new(*value, *value, *value));
            }
        }
        let scored = compute_ssim(&image, &image, 0, 0, 0, 2, 2);
        assert!((scored - 0.0018991233704712925).abs() < 1e-12);
    }
}
