// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::path::Path;

use crate::block::Block;
use crate::error::Result;
use crate::evaluate::{Evaluate, psnr_two_frames};
use crate::frame::Frame;
use crate::log::Log;
use crate::match_block::BlockMatcher;
use crate::publish;

/// Match blocks between the carried frame and the next frame, then write pframe and residual files.
///
/// When PSNR is at least 10, matched pixels are copied onto `next` before the redraw decision.
/// A redraw still leaves that copy in place. The success path copies a second time; repeating the
/// copy does not change pixels. `next` is what the driver carries into the following pair.
pub fn run(
    evaluator: &impl Evaluate,
    matcher: &BlockMatcher,
    current: &Frame,
    next: &mut Frame,
    compressed: &Frame,
    block_size: i32,
    bleed: i32,
    predictive_path: &Path,
    residual_path: &Path,
    log: &mut Log,
) -> Result<()> {
    let blocks_x = (current.width() / block_size) as usize;
    let blocks_y = (current.height() / block_size) as usize;
    let mut grid = vec![vec![None; blocks_y]; blocks_x];
    let mut stationary = 0i32;
    let mut moving = 0i32;

    let psnr = psnr_two_frames(current, next);
    if psnr < 10.0 {
        println!("PSNR {psnr}");
        println!("PSNR is low - not going to match blocks");
    } else {
        for block_x in 0..blocks_x {
            for block_y in 0..blocks_y {
                let x = block_x as i32 * block_size;
                let y = block_y as i32 * block_size;
                grid[block_x][block_y] = Some(classify_block(
                    evaluator,
                    matcher,
                    current,
                    next,
                    compressed,
                    x,
                    y,
                    block_size,
                    &mut stationary,
                    &mut moving,
                ));
            }
        }
        copy_matched(next, current, &grid, block_size);
    }

    let (threshold, missing_pixels) = redraw_counts(
        current.width(),
        current.height(),
        block_size,
        bleed,
        stationary + moving,
    );
    log.info(&format!("Comparing {threshold} < {missing_pixels}"));

    if threshold < missing_pixels {
        log.info("Too many missing blocks - conducting redraw");
        publish::publish_blocks(predictive_path, std::iter::empty())?;
        publish::publish_blocks(residual_path, std::iter::empty())?;
    } else {
        log.info(&format!("matched moving blocks: {moving}"));
        let kept = grid
            .iter()
            .flatten()
            .flatten()
            .copied()
            .filter(|block| !block.is_rejected());
        publish::publish_blocks(predictive_path, kept)?;
        publish::publish_blocks(residual_path, pack_residuals(&grid))?;
        copy_matched(next, current, &grid, block_size);
    }
    Ok(())
}

fn classify_block(
    evaluator: &impl Evaluate,
    matcher: &BlockMatcher,
    current: &Frame,
    next: &Frame,
    compressed: &Frame,
    x: i32,
    y: i32,
    block_size: i32,
    stationary: &mut i32,
    moving: &mut i32,
) -> Block {
    if evaluator.accepts(current, next, compressed, x, y, x, y, block_size) {
        *stationary += 1;
        return Block::new(x, y, x, y, 1.0);
    }

    let matched = matcher
        .match_block(current, next, x, y, block_size)
        .reverse();
    if evaluator.accepts(
        current,
        next,
        compressed,
        matched.x_start,
        matched.y_start,
        matched.x_end,
        matched.y_end,
        block_size,
    ) {
        *moving += 1;
        return Block::new(
            matched.x_start,
            matched.y_start,
            matched.x_end,
            matched.y_end,
            1.0,
        );
    }

    Block::new(x, y, x, y, -1.0)
}

fn copy_matched(next: &mut Frame, current: &Frame, grid: &[Vec<Option<Block>>], block_size: i32) {
    for row in grid {
        for block in row.iter().flatten() {
            if block.is_rejected() {
                continue;
            }
            for x in 0..block_size {
                for y in 0..block_size {
                    let color = current.get_color(block.x_end + x, block.y_end + y);
                    next.set_color(block.x_start + x, block.y_start + y, color);
                }
            }
        }
    }
}

/// Missing-block count uses full-frame integer division, which can exceed the number of visited blocks.
pub fn redraw_counts(
    width: i32,
    height: i32,
    block_size: i32,
    bleed: i32,
    found: i32,
) -> (i32, i32) {
    let max_blocks_possible = (height * width) / (block_size * block_size);
    let missing_blocks = max_blocks_possible - found;
    let area = (block_size + bleed) * (block_size + bleed);
    let missing_pixels = missing_blocks * area;
    let threshold = ((width * height) as f64 * 0.95) as i32;
    (threshold, missing_pixels)
}

fn pack_residuals(grid: &[Vec<Option<Block>>]) -> Vec<Block> {
    let mut missing = Vec::new();
    for row in grid {
        for block in row.iter().flatten() {
            if block.is_rejected() {
                missing.push(*block);
            }
        }
    }

    let dimension = (missing.len() as f64).sqrt() as i32 + 1;
    let mut packed = Vec::with_capacity(missing.len());
    let mut remaining = missing.into_iter();
    for x in 0..dimension {
        for y in 0..dimension {
            let Some(current) = remaining.next() else {
                return packed;
            };
            packed.push(Block::new(current.x_start, current.y_start, x, y, 0.0));
        }
    }
    packed
}

#[cfg(test)]
mod tests {
    use super::{copy_matched, pack_residuals, redraw_counts};
    use crate::block::Block;
    use crate::frame::{Color, Frame};

    #[test]
    fn redraw_threshold_matches_integer_arithmetic() {
        let (threshold, missing_pixels) = redraw_counts(100, 100, 30, 0, 0);
        assert_eq!(threshold, 9500);
        assert_eq!(missing_pixels, 9900);
        assert!(threshold < missing_pixels);

        let (threshold, missing_pixels) = redraw_counts(100, 100, 30, 0, 9);
        assert_eq!(missing_pixels, 1800);
        assert!(threshold > missing_pixels);
    }

    #[test]
    fn residuals_are_packed_x_major_on_a_sqrt_grid() {
        let grid = vec![vec![
            Some(Block::new(0, 0, 0, 0, -1.0)),
            Some(Block::new(0, 4, 0, 4, -1.0)),
            Some(Block::new(0, 8, 0, 8, 1.0)),
        ]];
        let packed = pack_residuals(&grid);
        assert_eq!(
            packed
                .iter()
                .map(|block| (block.x_start, block.y_start, block.x_end, block.y_end))
                .collect::<Vec<_>>(),
            vec![(0, 0, 0, 0), (0, 4, 0, 1)]
        );
    }

    #[test]
    fn copy_replaces_only_kept_blocks() {
        let current = Frame::filled(4, 4, Color::new(7, 8, 9));
        let mut next = Frame::filled(4, 4, Color::new(1, 1, 1));
        let grid = vec![vec![
            Some(Block::new(0, 0, 0, 0, 1.0)),
            Some(Block::new(0, 2, 0, 2, -1.0)),
        ]];
        copy_matched(&mut next, &current, &grid, 2);
        assert_eq!(next.get_color(0, 0), Color::new(7, 8, 9));
        assert_eq!(next.get_color(1, 1), Color::new(7, 8, 9));
        assert_eq!(next.get_color(0, 2), Color::new(1, 1, 1));
    }
}
