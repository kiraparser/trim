# Trim - Fast Trailing Space Remover

A fast, multi-threaded Rust command-line tool to find and remove trailing spaces from files.

## Features

- Multi-threaded processing using Rayon for parallel file handling
- Scan specific file extensions across directories
- Non-destructive by default, with optional `--fix` mode
- Scans all subdirectories (excluding hidden ones)
- Supports Windows, Mac, and Unix line endings

## Installation

```bash
git clone <repository-url>
cd trim
cargo build --release
```

## Usage
What you want to add to your `~/.bashrc`:

```bash
alias trim="trim --extensions py,rs,txt,md,json,example,js,html,css,gitignore,svg,yml,yaml"
```

### Basic Usage

```bash
# Scan for trailing spaces
./trim --extensions rs,py,js

# Fix trailing spaces in-place
./trim --extensions rs,py,js --fix

# Scan specific directory
./trim --extensions txt,md --directory /path/to/directory

# Verbose output
./trim --extensions rs,py --verbose
```

### Command Line Options

- `--extensions, -e`: Comma-separated file extensions to scan (without the dot)
- `--fix, -f`: Remove trailing spaces in-place (default: false)
- `--directory, -d`: Directory to scan (default: current directory)
- `--verbose, -v`: Show detailed output (default: false)
- `--help, -h`: Show help information

## Output

### Non-verbose mode (default)
Shows only the count of files with trailing spaces:
```
3
```

### Verbose mode (`--verbose`)
Shows detailed information:
```
Scanning directory: .
Extensions: rs, py, js
Fix mode: enabled

Found 15 files to process
  [00:00:01] [########################################] 15/15 files processed

Found trailing spaces in 3 files:

File: src/main.rs
   Lines with trailing spaces: [42, 67, 89]

File: tests/test.py
   Lines with trailing spaces: [12, 34]

Trailing spaces have been removed from all files!
```

## Testing

```bash
cargo test
```

## Dependencies

- `clap`: Command-line argument parsing
- `walkdir`: Directory traversal
- `rayon`: Parallel processing
- `anyhow`: Error handling
- `indicatif`: Progress bar display

## License

MIT License
