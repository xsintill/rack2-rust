use std::fs;
use std::path::Path;

// Set the maximum allowed lines per file.
// rack2-gui/src/app.rs is currently ~2750 lines, so this will fail until it is refactored.
const MAX_LINES: usize = 1500;

#[test]
fn test_file_sizes() {
    // Navigate from crates/rack2-core/tests/codebase_checks.rs to the workspace root
    // CARGO_MANIFEST_DIR points to crates/rack2-core
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let core_crate_path = Path::new(&manifest_dir);
    // workspace root is up two levels: crates/ -> root/
    let workspace_root = core_crate_path.parent().unwrap().parent().unwrap();
    let crates_dir = workspace_root.join("crates");

    let mut failed_files = Vec::new();

    if !crates_dir.exists() {
        panic!("Could not find crates directory at {:?}", crates_dir);
    }

    visit_dirs(&crates_dir, &mut |entry| {
        let path = entry.path();
        // Check only Rust files
        if path.extension().and_then(|s| s.to_str()) == Some("rs") {
            let content = fs::read_to_string(&path).unwrap_or_default();
            let line_count = content.lines().count();
            if line_count > MAX_LINES {
                failed_files.push((path.to_string_lossy().into_owned(), line_count));
            }
        }
    })
    .expect("Failed to walk directories");

    if !failed_files.is_empty() {
        println!("\n\n---------------------------------------------------");
        println!("FILE SIZE CHECK FAILED");
        println!("The following files exceed the {} line limit:", MAX_LINES);
        for (file, lines) in &failed_files {
            println!("  {}: {} lines", file, lines);
        }
        println!("Please refactor these files to improve maintainability and LLM compatibility.");
        println!("---------------------------------------------------\n");
        panic!("Found {} files exceeding the line limit.", failed_files.len());
    }
}

// Simple recursive directory walker
fn visit_dirs(dir: &Path, cb: &mut dyn FnMut(&fs::DirEntry)) -> std::io::Result<()> {
    if dir.is_dir() {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                visit_dirs(&path, cb)?;
            } else {
                cb(&entry);
            }
        }
    }
    Ok(())
}
