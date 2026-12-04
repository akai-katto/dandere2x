use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use dandere2x_rust::run_from_args;

fn temp_workspace() -> std::path::PathBuf {
    let unique = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("dandere2x_cli_{unique}"));
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn usage_and_invalid_integers_exit_as_errors() {
    let error = run_from_args(&["dandere2x_rust".to_string()]).unwrap_err();
    assert_eq!(
        error.to_string(),
        "usage: dandere2x_rust <workspace> <frame_count> <block_size> <matcher> <evaluator> <quality> <bleed>"
    );

    let error = run_from_args(&[
        "dandere2x_rust".to_string(),
        "workspace".to_string(),
        "nope".to_string(),
        "4".to_string(),
        "exhaustive".to_string(),
        "mse".to_string(),
        "90".to_string(),
        "1".to_string(),
    ])
    .unwrap_err();
    assert_eq!(error.to_string(), "invalid integer for frame_count: nope");

    let error = run_from_args(&[
        "dandere2x_rust".to_string(),
        "workspace".to_string(),
        "2".to_string(),
        "0".to_string(),
        "exhaustive".to_string(),
        "mse".to_string(),
        "90".to_string(),
        "1".to_string(),
    ])
    .unwrap_err();
    assert_eq!(error.to_string(), "block_size must be positive");
}

#[test]
fn unknown_matcher_and_evaluator_fail_before_waiting_for_frames() {
    let dir = temp_workspace();
    let error = run_from_args(&[
        "dandere2x_rust".to_string(),
        dir.display().to_string(),
        "2".to_string(),
        "4".to_string(),
        "diamond".to_string(),
        "mse".to_string(),
        "90".to_string(),
        "1".to_string(),
    ])
    .unwrap_err();
    assert_eq!(error.to_string(), "no valid block matcher selected");
    let log = fs::read_to_string(dir.join("dandere2x_rust.log")).unwrap();
    assert!(log.contains("no valid block matcher selected"));
    assert!(log.contains("block_matching_arg: diamond"));

    let error = run_from_args(&[
        "dandere2x_rust".to_string(),
        dir.display().to_string(),
        "2".to_string(),
        "4".to_string(),
        "exhaustive".to_string(),
        "lab".to_string(),
        "90".to_string(),
        "1".to_string(),
    ])
    .unwrap_err();
    assert_eq!(error.to_string(), "no valid evaluator selected");
    let _ = fs::remove_dir_all(dir);
}
