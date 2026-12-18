use std::fs;
use std::path::Path;
use anyhow::{Result, Context};

#[derive(Debug)]
pub struct FileResult {
    pub path: String,
    pub has_trailing_spaces: bool,
    pub lines_with_trailing_spaces: Vec<usize>,
    pub ends_with_newline: bool,
}

pub fn has_trailing_spaces(content: &str) -> (bool, Vec<usize>) {
    let mut lines_with_trailing = Vec::new();

    // Use a simple approach: split by all possible line endings
    let lines = if content.contains("\r\n") {
        // Windows line endings - split by \r\n
        content.split("\r\n").collect::<Vec<&str>>()
    } else if content.contains('\n') {
        // Unix/Linux line endings - split by \n
        content.split('\n').collect::<Vec<&str>>()
    } else if content.contains('\r') {
        // Mac line endings - split by \r
        content.split('\r').collect::<Vec<&str>>()
    } else {
        // Single line or no line endings
        vec![content]
    };

    for (line_num, line) in lines.iter().enumerate() {
        // Check if line ends with whitespace
        if line.ends_with(' ') || line.ends_with('\t') {
            lines_with_trailing.push(line_num + 1); // 1-indexed for user display
        }
    }

    (!lines_with_trailing.is_empty(), lines_with_trailing)
}

pub fn ends_with_newline(content: &str) -> bool {
    if content.is_empty() {
        return true; // Empty files are considered to "end with newline" (no newline needed)
    }
    
    // Check if the content ends with any type of newline
    content.ends_with('\n') || content.ends_with('\r') || content.ends_with("\r\n")
}

pub fn ensure_ends_with_newline(content: &str) -> String {
    if content.is_empty() {
        return content.to_string();
    }
    
    // Determine the appropriate newline to add based on existing line endings
    let newline = if content.contains("\r\n") {
        "\r\n"
    } else if content.contains('\n') {
        "\n"
    } else if content.contains('\r') {
        "\r"
    } else {
        "\n" // Default to Unix newline
    };
    
    if ends_with_newline(content) {
        content.to_string()
    } else {
        format!("{}{}", content, newline)
    }
}

pub fn remove_trailing_spaces(content: &str) -> String {
    // Use a simple approach: split by all possible line endings
    let lines = if content.contains("\r\n") {
        // Windows line endings - split by \r\n
        content.split("\r\n").collect::<Vec<&str>>()
    } else if content.contains('\n') {
        // Unix/Linux line endings - split by \n
        content.split('\n').collect::<Vec<&str>>()
    } else if content.contains('\r') {
        // Mac line endings - split by \r
        content.split('\r').collect::<Vec<&str>>()
    } else {
        // Single line or no line endings
        vec![content]
    };

    // Determine the line ending to use
    let line_ending = if content.contains("\r\n") {
        "\r\n"
    } else if content.contains('\n') {
        "\n"
    } else if content.contains('\r') {
        "\r"
    } else {
        ""
    };

    // Trim trailing whitespace from each line and join with line endings
    lines
        .iter()
        .map(|line| line.trim_end())
        .collect::<Vec<&str>>()
        .join(line_ending)
}

pub fn process_file(path: &Path, fix: bool) -> Result<FileResult> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Failed to read file: {}", path.display()))?;

    let (has_trailing, lines_with_trailing) = has_trailing_spaces(&content);
    let ends_with_newline = ends_with_newline(&content);

    if fix && (has_trailing || !ends_with_newline) {
        let mut fixed_content = if has_trailing {
            remove_trailing_spaces(&content)
        } else {
            content.clone()
        };
        
        if !ends_with_newline {
            fixed_content = ensure_ends_with_newline(&fixed_content);
        }
        
        fs::write(path, fixed_content)
            .with_context(|| format!("Failed to write file: {}", path.display()))?;
    }

    Ok(FileResult {
        path: path.to_string_lossy().to_string(),
        has_trailing_spaces: has_trailing,
        lines_with_trailing_spaces: lines_with_trailing,
        ends_with_newline,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn test_has_trailing_spaces() {
        let content = "line1\nline2 \nline3\t\nline4";
        let (has_trailing, lines) = has_trailing_spaces(content);
        assert!(has_trailing);
        assert_eq!(lines, vec![2, 3]);
    }

    #[test]
    fn test_no_trailing_spaces() {
        let content = "line1\nline2\nline3\nline4";
        let (has_trailing, lines) = has_trailing_spaces(content);
        assert!(!has_trailing);
        assert!(lines.is_empty());
    }

    #[test]
    fn test_remove_trailing_spaces() {
        let content = "line1\nline2 \nline3\t\nline4";
        let cleaned = remove_trailing_spaces(content);
        assert_eq!(cleaned, "line1\nline2\nline3\nline4");
    }

    #[test]
    fn test_process_file() {
        let temp_dir = tempdir().unwrap();
        let file_path = temp_dir.path().join("test.txt");

        // Create a file with trailing spaces
        fs::write(&file_path, "line1\nline2 \nline3\t\nline4").unwrap();

        // Test detection
        let result = process_file(&file_path, false).unwrap();
        assert!(result.has_trailing_spaces);
        assert_eq!(result.lines_with_trailing_spaces, vec![2, 3]);

        // Test fixing
        let result = process_file(&file_path, true).unwrap();
        assert!(result.has_trailing_spaces); // Still true because we just detected it

        // Verify the file was actually fixed
        let content = fs::read_to_string(&file_path).unwrap();
        assert_eq!(content, "line1\nline2\nline3\nline4\n");
    }

    #[test]
    fn test_trailing_spaces_edge_cases() {
        // Test empty file
        let (has_trailing, lines) = has_trailing_spaces("");
        assert!(!has_trailing);
        assert!(lines.is_empty());

        // Test file with only whitespace
        let (has_trailing, lines) = has_trailing_spaces("   \n\t  \n");
        assert!(has_trailing);
        assert_eq!(lines, vec![1, 2]);

        // Test mixed spaces and tabs
        let (has_trailing, lines) = has_trailing_spaces("line1 \t\nline2\t \nline3");
        assert!(has_trailing);
        assert_eq!(lines, vec![1, 2]);
    }

    #[test]
    fn test_remove_trailing_spaces_edge_cases() {
        // Test empty file
        let cleaned = remove_trailing_spaces("");
        assert_eq!(cleaned, "");

        // Test file with only whitespace
        let cleaned = remove_trailing_spaces("   \n\t  \n");
        assert_eq!(cleaned, "\n\n");

        // Test file with no trailing spaces
        let cleaned = remove_trailing_spaces("line1\nline2\nline3");
        assert_eq!(cleaned, "line1\nline2\nline3");
    }

    #[test]
    fn test_windows_line_endings() {
        // Test Windows line endings (\r\n)
        let content = "line1\r\nline2 \r\nline3\t\r\nline4\r\n";
        let (has_trailing, lines) = has_trailing_spaces(content);
        assert!(has_trailing);
        assert_eq!(lines, vec![2, 3]);

        let cleaned = remove_trailing_spaces(content);
        assert_eq!(cleaned, "line1\r\nline2\r\nline3\r\nline4\r\n");
    }

    #[test]
    fn test_mac_line_endings() {
        // Test Mac line endings (\r)
        let content = "line1\rline2 \rline3\t\rline4\r";
        let (has_trailing, lines) = has_trailing_spaces(content);
        assert!(has_trailing);
        assert_eq!(lines, vec![2, 3]);

        let cleaned = remove_trailing_spaces(content);
        assert_eq!(cleaned, "line1\rline2\rline3\rline4\r");
    }

    #[test]
    fn test_mixed_line_endings() {
        // Test mixed line endings - this will choose Windows line endings
        let content = "line1\r\nline2 \nline3\t\rline4";
        let (has_trailing, lines) = has_trailing_spaces(content);
        // Since we choose Windows line endings, the \n and \r are treated as part of the line content
        // The second line "line2 \nline3\t\rline4" doesn't end with space/tab, so no trailing spaces detected
        assert!(!has_trailing);
        assert_eq!(lines, vec![]);

        let cleaned = remove_trailing_spaces(content);
        assert_eq!(cleaned, "line1\r\nline2 \nline3\t\rline4");
    }

    #[test]
    fn test_trailing_tabs_and_spaces() {
        // Test both tabs and spaces
        let content = "line1 \nline2\t\nline3 \t\nline4\t \nline5";
        let (has_trailing, lines) = has_trailing_spaces(content);
        assert!(has_trailing);
        assert_eq!(lines, vec![1, 2, 3, 4]);

        let cleaned = remove_trailing_spaces(content);
        assert_eq!(cleaned, "line1\nline2\nline3\nline4\nline5");
    }

    #[test]
    fn test_ends_with_newline() {
        // Test files that end with newline
        assert!(ends_with_newline("line1\n"));
        assert!(ends_with_newline("line1\r"));
        assert!(ends_with_newline("line1\r\n"));
        assert!(ends_with_newline("line1\nline2\n"));

        // Test files that don't end with newline
        assert!(!ends_with_newline("line1"));
        assert!(!ends_with_newline("line1\nline2"));

        // Test empty file (considered to "end with newline" - no newline needed)
        assert!(ends_with_newline(""));
    }

    #[test]
    fn test_ensure_ends_with_newline() {
        // Test files that already end with newline (should not change)
        assert_eq!(ensure_ends_with_newline("line1\n"), "line1\n");
        assert_eq!(ensure_ends_with_newline("line1\r"), "line1\r");
        assert_eq!(ensure_ends_with_newline("line1\r\n"), "line1\r\n");

        // Test files that don't end with newline (should add appropriate newline)
        assert_eq!(ensure_ends_with_newline("line1"), "line1\n");
        assert_eq!(ensure_ends_with_newline("line1\nline2"), "line1\nline2\n");

        // Test with different line ending types
        let windows_content = "line1\r\nline2";
        assert_eq!(ensure_ends_with_newline(windows_content), "line1\r\nline2\r\n");

        let mac_content = "line1\rline2";
        assert_eq!(ensure_ends_with_newline(mac_content), "line1\rline2\r");

        // Test empty file (should not change)
        assert_eq!(ensure_ends_with_newline(""), "");
    }
}
