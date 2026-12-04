// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

/// Movement of one square from `(x_end, y_end)` in the previous frame to
/// `(x_start, y_start)` in the next frame. `sum == -1` means the block was rejected.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub x_start: i32,
    pub y_start: i32,
    pub x_end: i32,
    pub y_end: i32,
    pub sum: f64,
}

impl Block {
    pub fn new(x_start: i32, y_start: i32, x_end: i32, y_end: i32, sum: f64) -> Self {
        Self {
            x_start,
            y_start,
            x_end,
            y_end,
            sum,
        }
    }

    /// Swap the two ends. Predictive matching stores the search result backwards
    /// and flips it before the quality check.
    pub fn reverse(mut self) -> Self {
        std::mem::swap(&mut self.x_start, &mut self.x_end);
        std::mem::swap(&mut self.y_start, &mut self.y_end);
        self
    }

    pub fn is_rejected(&self) -> bool {
        self.sum == -1.0
    }
}
