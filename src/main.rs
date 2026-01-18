//! Minimal reproduction for mise cold start issue on Windows
//!
//! Run with: cargo run --release
//! Or with verbose simulation: cargo run --release -- --verbose
//!
//! On Windows, the non-verbose path (which creates MultiProgress) should be
//! noticeably slower than the verbose path (which skips MultiProgress).

use std::env;
use std::time::Instant;

use indicatif::{MultiProgress, ProgressBar, ProgressStyle};

fn main() {
    let args: Vec<String> = env::args().collect();
    let verbose = args.iter().any(|a| a == "--verbose" || a == "-v");

    println!("=== mise cold start reproduction ===");
    println!("verbose mode: {}", verbose);
    println!();

    // Measure console::user_attended_stderr()
    let start = Instant::now();
    let has_stderr = console::user_attended_stderr();
    let user_attended_time = start.elapsed();
    println!(
        "[1] console::user_attended_stderr() = {} ({:?})",
        has_stderr, user_attended_time
    );

    // Measure console::user_attended() (stdout)
    let start = Instant::now();
    let has_stdout = console::user_attended();
    let user_attended_stdout_time = start.elapsed();
    println!(
        "[2] console::user_attended() = {} ({:?})",
        has_stdout, user_attended_stdout_time
    );

    // This mimics MultiProgressReport::new() logic
    let start = Instant::now();
    let mp = if verbose || !has_stderr {
        println!("[3] Skipping MultiProgress (verbose={}, has_stderr={})", verbose, has_stderr);
        None
    } else {
        println!("[3] Creating MultiProgress...");
        Some(MultiProgress::new())
    };
    let mp_time = start.elapsed();
    println!("    MultiProgress decision took: {:?}", mp_time);

    // If we created a MultiProgress, measure adding a progress bar
    if let Some(ref mp) = mp {
        let start = Instant::now();
        let style = ProgressStyle::with_template("{prefix} {wide_msg} {spinner:.blue}").unwrap();
        let pb = mp.add(ProgressBar::new_spinner());
        pb.set_style(style);
        pb.set_prefix("test");
        pb.set_message("testing...");
        let add_time = start.elapsed();
        println!("[4] Adding ProgressBar took: {:?}", add_time);

        // Clean up
        pb.finish_and_clear();
    }

    // Total time simulation
    let total_start = Instant::now();

    // Simulate the full path mise takes
    let _has_stderr = console::user_attended_stderr();
    let _mp = if verbose || !has_stderr {
        None
    } else {
        Some(MultiProgress::new())
    };

    let total_time = total_start.elapsed();
    println!();
    println!("=== Summary ===");
    println!("Total simulated init time: {:?}", total_time);
    println!();
    println!("To compare, run:");
    println!("  cargo run --release          # without verbose (creates MultiProgress)");
    println!("  cargo run --release -- -v    # with verbose (skips MultiProgress)");
}
