// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use crate::evaluate::Evaluate;
use crate::frame::Frame;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FadeBlock {
    pub x: i32,
    pub y: i32,
    pub scalar: i32,
}

/// Scan blocks in x-major order and record fades that survive the quality check.
///
/// C++ stores `current_frame_copy` as another `shared_ptr` to the same frame.
/// A non-zero scalar is therefore applied before the check and left in place
/// when the check fails. Accepted fades are applied a second time by `update_frame`.
pub fn apply_fade(
    evaluator: &impl Evaluate,
    current: &mut Frame,
    next: &Frame,
    compressed: &Frame,
    block_size: i32,
) -> Vec<FadeBlock> {
    let mut kept = Vec::new();
    let blocks_x = current.width() / block_size;
    let blocks_y = current.height() / block_size;

    for block_x in 0..blocks_x {
        for block_y in 0..blocks_y {
            let x = block_x * block_size;
            let y = block_y * block_size;
            let scalar = scalar_for_block(current, next, x, y, block_size);
            if scalar == 0 {
                continue;
            }

            add_scalar(current, x, y, scalar, block_size);
            if evaluator.accepts(current, next, compressed, x, y, x, y, block_size) {
                kept.push(FadeBlock { x, y, scalar });
            }
        }
    }

    for fade in &kept {
        add_scalar(current, fade.x, fade.y, fade.scalar, block_size);
    }
    kept
}

pub fn scalar_for_block(current: &Frame, next: &Frame, x: i32, y: i32, block_size: i32) -> i32 {
    let mut sum = 0i64;
    for i in x..x + block_size {
        for j in y..y + block_size {
            let before = current.get_color(i, j);
            let after = next.get_color(i, j);
            sum += (after.r as i64 - before.r as i64)
                + (after.g as i64 - before.g as i64)
                + (after.b as i64 - before.b as i64);
        }
    }
    let denom = (block_size as i64) * (block_size as i64) * 3;
    let value = sum as f64 / denom as f64;
    value.round() as i32
}

fn add_scalar(frame: &mut Frame, x_start: i32, y_start: i32, scalar: i32, block_size: i32) {
    for x in x_start..x_start + block_size {
        for y in y_start..y_start + block_size {
            let color = frame.get_color(x, y).saturating_add_scalar(scalar);
            frame.set_color(x, y, color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::evaluate::Evaluator;
    use crate::frame::{Color, Frame};

    #[test]
    fn scalar_rounds_half_away_from_zero() {
        let current = Frame::filled(2, 2, Color::new(0, 0, 0));
        let mut next = Frame::filled(2, 2, Color::new(0, 0, 0));
        next.set_color(0, 0, Color::new(6, 0, 0));
        assert_eq!(scalar_for_block(&current, &next, 0, 0, 2), 1);

        let mut bright = Frame::filled(2, 2, Color::new(0, 0, 0));
        bright.set_color(0, 0, Color::new(6, 0, 0));
        let dark = Frame::filled(2, 2, Color::new(0, 0, 0));
        assert_eq!(scalar_for_block(&bright, &dark, 0, 0, 2), -1);

        let flat_next = Frame::filled(2, 2, Color::new(10, 10, 10));
        assert_eq!(scalar_for_block(&current, &flat_next, 0, 0, 2), 10);
    }

    #[test]
    fn accepted_uniform_fade_is_applied_twice() {
        let mut current = Frame::filled(4, 4, Color::new(0, 0, 0));
        let next = Frame::filled(4, 4, Color::new(10, 10, 10));
        let compressed = next.clone();
        let kept = apply_fade(&Evaluator::Mse, &mut current, &next, &compressed, 4);
        assert_eq!(
            kept,
            vec![FadeBlock {
                x: 0,
                y: 0,
                scalar: 10
            }]
        );
        assert_eq!(current.get_color(0, 0), Color::new(20, 20, 20));
        assert_eq!(current.get_color(3, 3), Color::new(20, 20, 20));
    }

    #[test]
    fn rejected_fade_stays_applied_once() {
        let mut current = Frame::filled(2, 2, Color::new(0, 0, 0));
        let mut next = Frame::filled(2, 2, Color::new(0, 0, 0));
        next.set_color(0, 0, Color::new(10, 10, 10));
        let compressed = next.clone();
        let kept = apply_fade(&Evaluator::Mse, &mut current, &next, &compressed, 2);
        assert!(kept.is_empty());
        assert_eq!(current.get_color(0, 0), Color::new(3, 3, 3));
        assert_eq!(current.get_color(1, 1), Color::new(3, 3, 3));
    }
}
