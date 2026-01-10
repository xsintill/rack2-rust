use super::*;
use std::fs;

#[test]
fn test_offline_rendering_default() {
    let args = vec!["rack2-cli".to_string(), "10".to_string()];
    run(&args, 1);
    assert!(fs::metadata("output.wav").is_ok());
    // Cleanup
    let _ = fs::remove_file("output.wav");
}

#[test]
#[should_panic(expected = "failed to load patch file")]
fn test_invalid_patch_file() {
    let patch_content = "invalid json";
    let patch_path = "invalid_patch.json";
    fs::write(patch_path, patch_content).unwrap();

    let args = vec!["rack2-cli".to_string(), patch_path.to_string()];
    let result = std::panic::catch_unwind(|| {
        run(&args, 1);
    });

    let _ = fs::remove_file(patch_path);
    // Propagate panic if it happened, or panic if it didn't
    match result {
        Ok(_) => panic!("Should have panicked"),
        Err(e) => std::panic::resume_unwind(e),
    }
}

#[test]
#[should_panic(expected = "failed to create wav file")]
fn test_wav_creation_failure() {
    // Create a directory named "output.wav" to block file creation
    // If it already exists as file, remove it
    if fs::metadata("output.wav").is_ok() {
        if fs::metadata("output.wav").unwrap().is_dir() {
            // Already dir
        } else {
            fs::remove_file("output.wav").unwrap();
            fs::create_dir("output.wav").unwrap();
        }
    } else {
        fs::create_dir("output.wav").unwrap();
    }

    let args = vec!["rack2-cli".to_string(), "10".to_string()];
    let result = std::panic::catch_unwind(|| {
        run(&args, 1);
    });

    // Cleanup
    let _ = fs::remove_dir("output.wav");

    match result {
        Ok(_) => panic!("Should have panicked"),
        Err(e) => std::panic::resume_unwind(e),
    }
}

#[test]
fn test_overflow_blocks() {
    let huge_number = "9".repeat(100);
    let args = vec!["rack2-cli".to_string(), huge_number];
    run(&args, 1);
    // Should run offline with 100 blocks (default)
    assert!(fs::metadata("output.wav").is_ok());
    let _ = fs::remove_file("output.wav");
}

#[test]
fn test_offline_rendering_patch_file() {
    let patch_content = r#"{ "modules": [], "cables": [] }"#;
    let patch_path = "test_patch_offline.json";
    fs::write(patch_path, patch_content).unwrap();

    let args = vec!["rack2-cli".to_string(), "10".to_string(), patch_path.to_string()];
    run(&args, 1);

    assert!(fs::metadata("output.wav").is_ok());

    // Cleanup
    let _ = fs::remove_file("output.wav");
    let _ = fs::remove_file(patch_path);
}

#[test]
fn test_realtime_playback() {
    let args = vec!["rack2-cli".to_string(), "--realtime".to_string()];
    run(&args, 2); // Returns after 2 loops
}

#[test]
fn test_main_function() {
    // This calls main(), which uses actual env args.
    // As long as we don't pass --realtime to the test runner in a way main sees it as its own arg,
    // it should run offline mode (default) and exit.
    // However, cargo test args might be visible.
    // main skips arg[0].
    // If cargo test passes flags, main might misinterpret them?
    // main looks for ".json" and digits.
    // If no digits found, blocks = 100.
    // If no json found, loads default patch.
    // Should be safe to call.
    main();

    // Cleanup
    let _ = fs::remove_file("output.wav");
}
