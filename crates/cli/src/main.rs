mod json;

use std::env;
use std::process::ExitCode;
use std::sync::atomic::AtomicBool;

use wipecheck_core::compare::Comparison;
use wipecheck_core::model::{Fate, Progress, ScanReport};
use wipecheck_core::system::read_system_info;
use wipecheck_core::{Message, ScanResult, SkippedFolders, scan};

fn print_report(report: &ScanReport) {
    for (heading, fate) in [
        ("YOU WOULD LOSE", Fate::Lost),
        ("CHECK THESE YOURSELF", Fate::Unknown),
        ("IN THE CLOUD", Fate::Cloud),
        ("CAN BE DOWNLOADED AGAIN", Fate::Redownload),
    ] {
        let items: Vec<_> = report.items.iter().filter(|item| item.fate == fate).collect();
        println!("\n{heading} ({})", items.len());
        for item in items {
            println!("  {:<9} {}: {}", item.category.name(), item.title, item.reason);
        }
    }
    for problem in &report.problems {
        println!("\nNot checked: {}. {}", problem.path, problem.message);
    }
    if !report.beside_windows.is_empty() {
        let drives: Vec<_> = report.beside_windows.iter().map(|beside| beside.drive.as_str()).collect();
        let drives = drives.join(", ");
        println!("\nOn the same disk as Windows: {drives}. Delete only the partition with Windows to keep them.");
    }
    if let Some(Comparison { created_at, folder, saved, changed, .. }) = &report.comparison {
        println!(
            "\nThe copy of {created_at} in {folder}: {} items are saved, {} have changed.",
            saved.len(),
            changed.len()
        );
    }
    println!("\nDone in {:.1} s", report.duration_ms as f64 / 1000.0);
}

fn run() -> Result<(), Message> {
    let system = read_system_info()?;
    let is_cancelled = AtomicBool::new(false);
    let show_progress = |step: Progress| eprintln!("[{}/{}] {}", step.done, step.total, step.label);
    let Some(ScanResult { report, .. }) = scan(&system, &SkippedFolders::default(), &is_cancelled, &show_progress)
    else {
        return Ok(());
    };
    if env::args().any(|argument| argument == "--json") {
        println!("{}", json::to_json(&report).map_err(|error| error.to_string())?);
    } else {
        print_report(&report);
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Wipecheck stopped: {error}");
            ExitCode::FAILURE
        }
    }
}
