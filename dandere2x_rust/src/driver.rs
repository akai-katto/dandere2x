// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::error::{Error, Result};
use crate::evaluate::Evaluator;
use crate::fade::apply_fade;
use crate::frame::Frame;
use crate::log::Log;
use crate::match_block::BlockMatcher;
use crate::predict;
use crate::publish;

/// Walk `frame1.png` .. `frame{frame_count}.png` as overlapping pairs.
///
/// Frame 1 is loaded once. Each later frame is loaded from disk, then replaced
/// by the composited frame when the pair is finished. Fade runs before matching,
/// so it changes the PSNR of that pair.
pub fn driver_difference(
    workspace: &Path,
    frame_count: i32,
    block_size: i32,
    quality: i32,
    bleed: i32,
    matcher_name: &str,
    evaluator_name: &str,
) -> Result<()> {
    if block_size <= 0 {
        return Err(Error::new("block_size must be positive"));
    }

    let mut log = Log::open(workspace)?;
    log.info("Dandere2x Rust 0.1");
    log.info(&format!("evaluator_arg: {evaluator_name}"));
    log.info(&format!("block_matching_arg: {matcher_name}"));
    log.info(&format!("workspace: {}", workspace.display()));
    log.info(&format!("frame_count: {frame_count}"));
    log.info(&format!("block_size: {block_size}"));
    log.info(&format!("quality setting: {quality}"));

    let matcher = match BlockMatcher::parse(matcher_name) {
        Ok(matcher) => matcher,
        Err(error) => {
            log.error(&error.to_string());
            return Err(error);
        }
    };
    let evaluator = match Evaluator::parse(evaluator_name) {
        Ok(evaluator) => evaluator,
        Err(error) => {
            log.error(&error.to_string());
            return Err(error);
        }
    };

    let frame_path = |index: i32| -> PathBuf {
        workspace
            .join("noised_inputs")
            .join(format!("frame{index}.png"))
    };

    let frame1_path = frame_path(1);
    wait_for_file(&frame1_path, &mut log);
    let mut frame_1 = Frame::load(&frame1_path)?;

    for x in 1..frame_count {
        log.info(&format!("Current Frame: {x}"));
        let predictive_path = workspace
            .join("pframe_data")
            .join(format!("pframe_{x}.txt"));
        let residual_path = workspace
            .join("residual_data")
            .join(format!("residual_{x}.txt"));
        let fade_path = workspace.join("fade_data").join(format!("fade_{x}.txt"));

        let frame2_path = frame_path(x + 1);
        wait_for_file(&frame2_path, &mut log);
        let mut frame_2 = Frame::load(&frame2_path)?;
        let frame_2_compressed = Frame::load_compressed(&frame2_path, quality)?;

        let fades = apply_fade(
            &evaluator,
            &mut frame_1,
            &frame_2,
            &frame_2_compressed,
            block_size,
        );
        publish::publish_fades(&fade_path, &fades)?;

        predict::run(
            &evaluator,
            &matcher,
            &frame_1,
            &mut frame_2,
            &frame_2_compressed,
            block_size,
            bleed,
            &predictive_path,
            &residual_path,
            &mut log,
        )?;

        frame_1 = frame_2;
    }

    Ok(())
}

fn wait_for_file(path: &Path, log: &mut Log) {
    let mut count = 0;
    while !path.exists() {
        thread::sleep(Duration::from_millis(100));
        count += 1;
        if count % 10 == 0 {
            log.warn(&format!(
                "Waiting for file more than 1 sec: {}",
                path.display()
            ));
            count = 0;
        }
    }
}
