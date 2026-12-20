use crate::Violation;
use std::path::Path;

const MAX_SOURCE_LINES: usize = 200;
const MAX_TEST_LINES: usize = 300;

pub struct FileLengthOps;

impl FileLengthOps {
    pub fn lint(path: &Path, _syntax: &syn::File) -> Vec<Violation> {
        let mut violations = Vec::new();

        let Ok(content) = std::fs::read_to_string(path) else {
            return violations;
        };
        let max_allowed = Self::max_allowed_lines(path);
        let lines = Self::source_line_count(&content);
        if lines > max_allowed {
            violations.push(Violation {
                file: path.to_path_buf(),
                line: 1,
                column: 1,
                message: format!(
                    "File exceeds {max_allowed}-line limit (current: {lines}, excluding tests). Treat this as a responsibility-boundary failure: split by cohesive concerns, not by moving arbitrary lines."
                ),
            });
        }

        violations
    }

    fn max_allowed_lines(path: &Path) -> usize {
        let path_str = path.to_string_lossy().replace('\\', "/");
        if path_str.contains("/tests/") || path_str.ends_with("tests.rs") {
            MAX_TEST_LINES
        } else {
            MAX_SOURCE_LINES
        }
    }

    fn source_line_count(content: &str) -> usize {
        /* WHY: Exclude test modules so production files are measured by source responsibility. */
        let mut lines = 0;
        let mut in_test_mod = false;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("#[cfg(test)]") {
                in_test_mod = true;
                continue;
            }
            if in_test_mod && (trimmed.starts_with("mod ") || trimmed.starts_with("pub mod ")) {
                break;
            }
            lines += 1;
        }
        lines
    }
}
