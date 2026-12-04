// This file is part of Dandere2x.
//
// Dandere2x is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;

pub struct Log {
    file: File,
}

impl Log {
    pub fn open(workspace: &Path) -> std::io::Result<Self> {
        let path = workspace.join("dandere2x_rust.log");
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)?;
        Ok(Self { file })
    }

    pub fn info(&mut self, message: &str) {
        self.write("INFO", message);
    }

    pub fn warn(&mut self, message: &str) {
        self.write("WARNING", message);
    }

    pub fn error(&mut self, message: &str) {
        self.write("ERROR", message);
    }

    fn write(&mut self, level: &str, message: &str) {
        let _ = writeln!(self.file, "{level} {message}");
        let _ = self.file.flush();
    }
}
