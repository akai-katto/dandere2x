use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use dandere2x_rust::{Color, Frame};

struct Workspace {
    dir: PathBuf,
}

impl Workspace {
    fn new() -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("dandere2x_golden_{unique}"));
        for name in ["noised_inputs", "pframe_data", "residual_data", "fade_data"] {
            fs::create_dir_all(dir.join(name)).unwrap();
        }
        Self { dir }
    }

    fn add_frame(&self, index: i32, frame: &Frame) {
        let path = self
            .dir
            .join("noised_inputs")
            .join(format!("frame{index}.png"));
        frame.write_png(&path).unwrap();
    }

    fn run(&self, frame_count: i32, evaluator: &str) {
        let mut args = vec![
            "dandere2x_rust".to_string(),
            self.dir.display().to_string(),
            frame_count.to_string(),
            "4".to_string(),
            "exhaustive".to_string(),
            evaluator.to_string(),
            "90".to_string(),
            "1".to_string(),
        ];
        if evaluator == "mse" && frame_count == 2 {
            args.push("ignored-extra".to_string());
        }
        dandere2x_rust::run_from_args(&args).unwrap();
    }

    fn records(&self, kind: &str, index: i32) -> Vec<i32> {
        let path = self
            .dir
            .join(format!("{kind}_data"))
            .join(format!("{kind}_{index}.txt"));
        records(&path)
    }
}

fn records(path: &Path) -> Vec<i32> {
    let raw = fs::read(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
    if raw.is_empty() {
        return Vec::new();
    }
    let text = String::from_utf8(raw).unwrap().replace("\r\n", "\n");
    assert!(text.ends_with('\n'), "{}", path.display());
    text.split('\n')
        .filter(|line| !line.is_empty())
        .map(|line| line.parse().unwrap())
        .collect()
}

fn black() -> Frame {
    Frame::filled(8, 8, Color::new(0, 0, 0))
}

fn level(value: u8) -> Frame {
    Frame::filled(8, 8, Color::new(value, value, value))
}

fn matched_blocks() -> Vec<i32> {
    vec![0, 0, 0, 0, 0, 4, 0, 4, 4, 0, 4, 0, 4, 4, 4, 4]
}

fn fade_tens() -> Vec<i32> {
    vec![0, 0, 10, 0, 4, 10, 4, 0, 10, 4, 4, 10]
}

fn export_fixtures(frames: &[(&str, &Frame)]) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    fs::create_dir_all(&dir).unwrap();
    for (name, frame) in frames {
        frame.write_png(&dir.join(name)).unwrap();
    }
}

#[test]
fn identical_black_frames_keep_every_stationary_block() {
    let frame = black();
    export_fixtures(&[("black.png", &frame)]);
    let workspace = Workspace::new();
    workspace.add_frame(1, &frame);
    workspace.add_frame(2, &frame);
    workspace.run(2, "mse");

    assert_eq!(workspace.records("fade", 1), Vec::<i32>::new());
    assert_eq!(workspace.records("pframe", 1), matched_blocks());
    assert_eq!(workspace.records("residual", 1), Vec::<i32>::new());
}

#[test]
fn uniform_brightness_step_fades_and_redraws() {
    let before = black();
    let after = level(10);
    export_fixtures(&[("level10.png", &after)]);
    let workspace = Workspace::new();
    workspace.add_frame(1, &before);
    workspace.add_frame(2, &after);
    workspace.run(2, "mse");

    assert_eq!(workspace.records("fade", 1), fade_tens());
    assert_eq!(workspace.records("pframe", 1), Vec::<i32>::new());
    assert_eq!(workspace.records("residual", 1), Vec::<i32>::new());
}

#[test]
fn next_pair_sees_the_unmatched_frame_not_the_faded_one() {
    let workspace = Workspace::new();
    workspace.add_frame(1, &black());
    workspace.add_frame(2, &level(10));
    workspace.add_frame(3, &level(10));
    workspace.run(3, "mse");

    assert_eq!(workspace.records("fade", 1), fade_tens());
    assert_eq!(workspace.records("pframe", 1), Vec::<i32>::new());
    assert_eq!(workspace.records("fade", 2), Vec::<i32>::new());
    assert_eq!(workspace.records("pframe", 2), matched_blocks());
    assert_eq!(workspace.records("residual", 2), Vec::<i32>::new());
}

#[test]
fn ssim_keeps_the_same_blocks_as_mse_for_identical_black() {
    let frame = black();
    let workspace = Workspace::new();
    workspace.add_frame(1, &frame);
    workspace.add_frame(2, &frame);
    workspace.run(2, "ssim");
    assert_eq!(workspace.records("fade", 1), Vec::<i32>::new());
    assert_eq!(workspace.records("pframe", 1), matched_blocks());
    assert_eq!(workspace.records("residual", 1), Vec::<i32>::new());
}

#[test]
fn low_psnr_spike_writes_no_prediction() {
    let before = Frame::filled(4, 4, Color::new(0, 0, 0));
    let mut spike = before.clone();
    spike.set_color(0, 0, Color::new(255, 255, 255));
    let workspace = Workspace::new();
    workspace.add_frame(1, &before);
    workspace.add_frame(2, &spike);
    workspace.run(2, "mse");

    assert_eq!(workspace.records("fade", 1), Vec::<i32>::new());
    assert_eq!(workspace.records("pframe", 1), Vec::<i32>::new());
    assert_eq!(workspace.records("residual", 1), Vec::<i32>::new());
}

fn cpp_binary() -> Option<PathBuf> {
    if let Ok(path) = std::env::var("DANDERE2X_CPP") {
        let path = PathBuf::from(path);
        if path.is_file() {
            return Some(path);
        }
    }
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    [
        "../dandere2x_cpp/cmake-build-release/dandere2x_cpp.exe",
        "../dandere2x_cpp/build/Release/dandere2x_cpp.exe",
        "../dandere2x_cpp/build/Debug/dandere2x_cpp.exe",
        "../dandere2x_cpp/build/dandere2x_cpp.exe",
        "../dandere2x_cpp/build/dandere2x_cpp",
    ]
    .into_iter()
    .map(|relative| root.join(relative))
    .find(|path| path.is_file())
}

fn cpp_command(binary: &Path) -> Command {
    let mut command = Command::new(binary);
    let mut prefix = std::ffi::OsString::new();
    if let Some(directory) = binary.parent() {
        prefix.push(directory);
        prefix.push(";");
    }
    let externals = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src/externals");
    if externals.is_dir() {
        prefix.push(externals);
        prefix.push(";");
    }
    if let Some(path) = std::env::var_os("PATH") {
        prefix.push(path);
    }
    command.env("PATH", prefix);
    command
}

#[test]
fn outputs_match_cpp_binary_when_present() {
    let Some(binary) = cpp_binary() else {
        eprintln!("dandere2x_cpp binary not found; skipped output diff");
        return;
    };

    let rust_workspace = Workspace::new();
    let cpp_workspace = Workspace::new();
    for workspace in [&rust_workspace, &cpp_workspace] {
        workspace.add_frame(1, &black());
        workspace.add_frame(2, &level(10));
        workspace.add_frame(3, &level(10));
    }
    assert_same_outputs(&binary, &rust_workspace, &cpp_workspace, 3, "mse");
    assert_same_outputs(&binary, &rust_workspace, &cpp_workspace, 3, "ssim");

    let mut spike = Frame::filled(4, 4, Color::new(0, 0, 0));
    let before = spike.clone();
    spike.set_color(0, 0, Color::new(255, 255, 255));
    let rust_spike = Workspace::new();
    let cpp_spike = Workspace::new();
    for workspace in [&rust_spike, &cpp_spike] {
        workspace.add_frame(1, &before);
        workspace.add_frame(2, &spike);
    }
    assert_same_outputs(&binary, &rust_spike, &cpp_spike, 2, "mse");
    assert_same_outputs(&binary, &rust_spike, &cpp_spike, 2, "ssim");
}

fn assert_same_outputs(
    binary: &Path,
    rust_workspace: &Workspace,
    cpp_workspace: &Workspace,
    frame_count: i32,
    evaluator: &str,
) {
    rust_workspace.run(frame_count, evaluator);
    let status = cpp_command(binary)
        .arg(&cpp_workspace.dir)
        .args([
            frame_count.to_string(),
            "4".to_string(),
            "exhaustive".to_string(),
            evaluator.to_string(),
            "90".to_string(),
            "1".to_string(),
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .unwrap_or_else(|error| panic!("failed to start {}: {error}", binary.display()));
    assert!(status.success(), "cpp exited with {status}");

    for index in 1..frame_count {
        for kind in ["fade", "pframe", "residual"] {
            assert_eq!(
                rust_workspace.records(kind, index),
                cpp_workspace.records(kind, index),
                "{evaluator} {kind}_{index}"
            );
        }
    }
}
