// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::fs;
use std::path::{Path, PathBuf};

use crate::block::Block;
use crate::error::Result;
use crate::fade::FadeBlock;

/// `ofstream` on Windows translates `\n` to `\r\n`. Python opens these files in text mode.
const NL: &str = if cfg!(windows) { "\r\n" } else { "\n" };

pub fn publish_blocks(path: &Path, blocks: impl IntoIterator<Item = Block>) -> Result<()> {
    let mut text = String::new();
    for block in blocks {
        if block.is_rejected() {
            continue;
        }
        push_line(&mut text, block.x_start);
        push_line(&mut text, block.y_start);
        push_line(&mut text, block.x_end);
        push_line(&mut text, block.y_end);
    }
    publish_text(path, &text)
}

pub fn publish_fades(path: &Path, fades: &[FadeBlock]) -> Result<()> {
    let mut text = String::new();
    for fade in fades {
        push_line(&mut text, fade.x);
        push_line(&mut text, fade.y);
        push_line(&mut text, fade.scalar);
    }
    publish_text(path, &text)
}

fn push_line(text: &mut String, value: i32) {
    text.push_str(&value.to_string());
    text.push_str(NL);
}

fn publish_text(path: &Path, text: &str) -> Result<()> {
    let temp = temp_path(path);
    fs::write(&temp, text)?;
    fs::rename(&temp, path)?;
    Ok(())
}

fn temp_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".temp");
    PathBuf::from(name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::block::Block;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn empty_publish_is_zero_bytes_and_temp_is_renamed() {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("dandere2x_publish_{unique}"));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("fade_1.txt");
        publish_fades(&path, &[]).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"");
        assert!(!temp_path(&path).exists());

        publish_blocks(
            &path,
            [Block::new(1, 2, 3, 4, 1.0), Block::new(9, 9, 9, 9, -1.0)],
        )
        .unwrap();
        let raw = fs::read(&path).unwrap();
        let text = String::from_utf8(raw).unwrap().replace("\r\n", "\n");
        assert_eq!(text, "1\n2\n3\n4\n");
        let _ = fs::remove_dir_all(dir);
    }
}
