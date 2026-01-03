// src/main.rs
use arboard::Clipboard;
use glob::glob;
use std::{
    fs::{self, File},
    io::{self, BufRead, BufReader},
    path::Path,
};

fn main() -> io::Result<()> {
    // Check for output file argument
    let output_to_file = std::env::args().nth(1).unwrap_or_default();
    let output_to_clipboard = output_to_file.is_empty();
    
    let include_file = File::open(".prompt_files").map_err(|e| {
        if e.kind() == std::io::ErrorKind::NotFound {
            eprintln!("Error: .prompt_files not found in current directory");
            std::process::exit(1);
        }
        e
    })?;

    let reader = BufReader::new(include_file);
    let mut output = String::new();
    let mut in_block_comment = false;

    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();

        // Toggle block comments
        if trimmed == "'''" {
            in_block_comment = !in_block_comment;
            if !in_block_comment {
                output.push_str("\n\n"); // close block with spacing
            }
            continue;
        }

        // Inside block comment → copy raw
        if in_block_comment {
            output.push_str(&line);
            output.push('\n');
            continue;
        }

        // Skip empty lines and real comments outside blocks
        if trimmed.is_empty() || trimmed.starts_with('#') {
            output.push_str(&line);
            output.push('\n');
            continue;
        }

        // Glob pattern (e.g. app/Totnaks/*)
        if trimmed.contains('*') || trimmed.contains('?') || trimmed.contains('[') {
            match glob(trimmed) {
                Ok(paths) => {
                    let mut matched: Vec<_> = paths.filter_map(|p| p.ok()).collect();
                    matched.sort_by_key(|p| p.display().to_string());

                    for path in matched {
                        let path = path.as_path();
                        if path.is_file() {
                            dump_file(path, &mut output)?;
                        }
                    }
                }
                Err(e) => eprintln!("Warning: Invalid glob pattern '{trimmed}': {e}"),
            }
            continue;
        }

        // Regular path
        let path = Path::new(trimmed);
        if !path.exists() {
            eprintln!("Warning: Not found: {trimmed}");
            continue;
        }

        if path.is_file() {
            dump_file(path, &mut output)?;
        } else if path.is_dir() {
            dump_dir(path, &mut output)?;
        }
    }

    if output_to_clipboard {
        // Copy to clipboard
        match Clipboard::new() {
            Ok(mut cb) => {
                if let Err(e) = cb.set_text(&output) {
                    eprintln!("Failed to copy to clipboard: {e}");
                    std::process::exit(1);
                }
            }
            Err(e) => {
                eprintln!("Clipboard error: {e}");
                std::process::exit(1);
            }
        }
        println!("BOOM! {} characters blasted into clipboard.", output.len());
    } else {
        // Write to file - use match instead of map_err with ?
        match fs::write(&output_to_file, &output) {
            Ok(_) => {
                println!("BOOM! {} characters written to {}.", output.len(), output_to_file);
            }
            Err(e) => {
                eprintln!("Failed to write to file '{}': {}", output_to_file, e);
                std::process::exit(1);
            }
        }
    }
    
    Ok(())
}

fn dump_dir(dir: &Path, output: &mut String) -> io::Result<()> {
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|e| e.path());

    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            dump_dir(&path, output)?;
        } else if path.is_file() {
            dump_file(&path, output)?;
        }
    }
    Ok(())
}

fn dump_file(file: &Path, output: &mut String) -> io::Result<()> {
    let content = fs::read_to_string(file)
        .unwrap_or_else(|_| "<binary or unreadable>".to_string());

    output.push_str(&format!("{}\n{}\n\n", file.display(), content));
    Ok(())
}
