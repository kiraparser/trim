use clap::Parser;
use walkdir::WalkDir;
use rayon::prelude::*;
use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use trim::{process_file, FileResult};

#[derive(Parser)]
#[command(name = "trim")]
#[command(about = "A fast, multi-threaded tool to find and fix trailing spaces in files")]
struct Args {
    /// Comma-separated file extensions to scan (without the dot)
    #[arg(short, long, value_delimiter = ',')]
    extensions: Vec<String>,

    /// Fix trailing spaces in-place
    #[arg(short, long)]
    fix: bool,

    /// Directory to scan (defaults to current directory)
    #[arg(short, long, default_value = ".")]
    directory: String,

    /// Verbose output showing detailed information
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.extensions.is_empty() {
        eprintln!("Error: At least one extension must be specified with --extensions");
        std::process::exit(1);
    }

    // Normalize extensions (remove dots if present)
    let extensions: Vec<String> = args.extensions
        .iter()
        .map(|ext| {
            if ext.starts_with('.') {
                ext[1..].to_string()
            } else {
                ext.clone()
            }
        })
        .collect();

    if args.verbose {
        println!("Scanning directory: {}", args.directory);
        println!("Extensions: {}", extensions.join(", "));
        println!("Fix mode: {}", if args.fix { "enabled" } else { "disabled" });
        println!();
    }

    // Helper function to check if any path component (except the starting directory) is hidden
    let is_hidden = |entry: &walkdir::DirEntry| -> bool {
        let start_path = std::path::Path::new(&args.directory);
        let entry_path = entry.path();
        
        // Get the relative path from the starting directory
        if let Ok(relative_path) = entry_path.strip_prefix(start_path) {
            // Check if any component in the relative path is hidden
            relative_path.components().any(|component| {
                if let std::path::Component::Normal(name) = component {
                    name.to_str().map(|s| s.starts_with('.')).unwrap_or(false)
                } else {
                    false
                }
            })
        } else {
            // If we can't get a relative path, fall back to checking all components
            entry_path.components().any(|component| {
                if let std::path::Component::Normal(name) = component {
                    name.to_str().map(|s| s.starts_with('.')).unwrap_or(false)
                } else {
                    false
                }
            })
        }
    };

    // Collect all files to process
    let mut files_to_process = Vec::new();

    for entry in WalkDir::new(&args.directory)
        .into_iter()
        .filter_entry(|e| !is_hidden(e))
        .filter_map(|e| e.ok())
        .filter(|e| e.file_type().is_file())
    {
        let path = entry.path();

        // Check if file has one of the specified extensions
        if let Some(extension) = path.extension()
            .and_then(|ext| ext.to_str())
        {
            if extensions.contains(&extension.to_string()) {
                files_to_process.push(path.to_path_buf());
            }
        }
    }

    if files_to_process.is_empty() {
        println!("No files found with the specified extensions.");
        return Ok(());
    }

    if args.verbose {
        println!("Found {} files to process", files_to_process.len());
    }

    // Create progress bar (only in verbose mode)
    let pb = if args.verbose {
        let pb = ProgressBar::new(files_to_process.len() as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} files processed")
                .unwrap()
                .progress_chars("#>-"),
        );
        Some(pb)
    } else {
        None
    };

    // Process files in parallel
    let results: Vec<FileResult> = files_to_process
        .par_iter()
        .map(|path| {
            let result = process_file(path, args.fix);
            if let Some(ref pb) = pb {
                pb.inc(1);
            }
            result
        })
        .collect::<Result<Vec<_>>>()?;

    if let Some(pb) = pb {
        pb.finish_with_message("Processing complete!");
    }

    // Report results
    let files_with_trailing: Vec<_> = results
        .iter()
        .filter(|result| result.has_trailing_spaces)
        .collect();

    let files_without_newline: Vec<_> = results
        .iter()
        .filter(|result| !result.ends_with_newline)
        .collect();

    let total_issues = files_with_trailing.len() + files_without_newline.len();

    if total_issues == 0 {
        if args.verbose {
            println!("\nNo issues found in any files!");
        } else {
            println!("0");
        }
    } else {
        if args.verbose {
            if !files_with_trailing.is_empty() {
                println!("\nFound trailing spaces in {} files:", files_with_trailing.len());
                for result in &files_with_trailing {
                    println!("\nFile: {}", result.path);
                    println!("   Lines with trailing spaces: {:?}", result.lines_with_trailing_spaces);
                }
            }

            if !files_without_newline.is_empty() {
                println!("\nFound {} files that don't end with newline:", files_without_newline.len());
                for result in &files_without_newline {
                    println!("   {}", result.path);
                }
            }

            if args.fix {
                println!("\nIssues have been fixed in all files!");
            } else {
                println!("\nUse --fix to automatically fix trailing spaces and missing newlines");
            }
        } else {
            // Non-verbose mode: just show the total count
            println!("{}", total_issues);
        }
    }

    Ok(())
}
