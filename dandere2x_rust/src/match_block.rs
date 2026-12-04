// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use crate::block::Block;
use crate::error::{Error, Result};
use crate::evaluate::compute_mse;
use crate::frame::Frame;

/// Block search selected by the CLI. Only exhaustive search is wired up in the C++ binary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockMatcher {
    Exhaustive,
}

impl BlockMatcher {
    pub fn parse(name: &str) -> Result<Self> {
        match name {
            "exhaustive" => Ok(Self::Exhaustive),
            _ => Err(Error::new("no valid block matcher selected")),
        }
    }

    /// Probe a block in `next` at `(x, y)`.
    ///
    /// The C++ exhaustive search builds a one-point vector at that same coordinate.
    /// `max_box` is unused, so this cannot find a motion vector.
    pub fn match_block(
        &self,
        current: &Frame,
        next: &Frame,
        x: i32,
        y: i32,
        block_size: i32,
    ) -> Block {
        match self {
            Self::Exhaustive => {
                let sum = compute_mse(next, current, x, y, x, y, block_size);
                Block::new(x, y, x, y, sum)
            }
        }
    }
}
