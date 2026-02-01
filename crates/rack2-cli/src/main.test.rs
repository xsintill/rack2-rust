use super::*;
use std::env;
use std::fs;
use std::io::ErrorKind;
use std::sync::atomic::{AtomicUsize, Ordering};

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn with_temp_cwd<F: FnOnce()>(f: F) {
    let original_dir = env::current_dir().unwrap();
    let base = env::temp_dir();
    let counter = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
    let dir = base.join(format!("rack2_cli_test_{}_{}", std::process::id(), counter));
    if let Err(e) = fs::create_dir_all(&dir) {
        if e.kind() == ErrorKind::AlreadyExists {
            let _ = fs::remove_file(&dir);
            fs::create_dir_all(&dir).unwrap();
        } else {
            panic!("failed to create temp dir {:?}: {}", dir, e);
        }
    }
    env::set_current_dir(&dir).unwrap();

    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f));

    if let Err(e) = env::set_current_dir(&original_dir) {
        eprintln!("Failed to restore current dir to {:?}: {}", original_dir, e);
    }
    let _ = fs::remove_dir_all(&dir);

    if let Err(e) = result {
        std::panic::resume_unwind(e);
    }
}

#[test]
fn test_offline_rendering_default() {
    with_temp_cwd(|| {
        let args = vec!["rack2-cli".to_string(), "10".to_string()];
        run(&args, 1);
    });
}

#[test]
#[should_panic(expected = "failed to load patch file")]
fn test_invalid_patch_file() {
    with_temp_cwd(|| {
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
    });
}

#[test]
fn test_overflow_blocks() {
    with_temp_cwd(|| {
        let huge_number = "9".repeat(100);
        let args = vec!["rack2-cli".to_string(), huge_number];
        run(&args, 1);
        // Should run offline with 100 blocks (default) without panicking
    });
}

#[test]
#[should_panic(expected = "failed to load patch file")]
fn test_offline_rendering_patch_file() {
    with_temp_cwd(|| {
        let patch_path = "missing_patch.json";
        let args = vec!["rack2-cli".to_string(), "10".to_string(), patch_path.to_string()];
        run(&args, 1);
    });
}

#[test]
fn test_realtime_playback() {
    with_temp_cwd(|| {
        let args = vec!["rack2-cli".to_string(), "--realtime".to_string()];
        run(&args, 2); // Returns after 2 loops
    });
}

#[test]
fn test_main_function() {
    with_temp_cwd(|| {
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
        let _ = fs::remove_file("output.wav");
    });
}
