use crate::Violation;
use std::path::Path;

pub struct CommentStyleOps;

impl CommentStyleOps {
    pub fn lint(path: &Path, _syntax: &syn::File) -> Vec<Violation> {
        let mut violations = Vec::new();
        let Ok(content) = std::fs::read_to_string(path) else {
            return violations;
        };

        for (line_idx, line) in content.lines().enumerate() {
            let trimmed = line.trim();
            if let Some(message) = Self::violation_message(trimmed) {
                violations.push(Violation {
                    file: path.to_path_buf(),
                    line: line_idx + 1,
                    column: 1,
                    message: message.to_string(),
                });
            }
        }

        violations
    }

    fn violation_message(trimmed: &str) -> Option<&'static str> {
        if trimmed.starts_with("//") && !trimmed.starts_with("///") && !trimmed.starts_with("//!") {
            return Some(
                "Standard `//` comments are prohibited to save AI context. Use `/* WHY:`, `/// SAFETY:`, or `/// TODO:` for logic annotations.",
            );
        }
        let text = if trimmed.starts_with("///") {
            trimmed.trim_start_matches('/').trim()
        } else if trimmed.starts_with("/*") {
            trimmed.trim_start_matches("/*").trim()
        } else {
            return None;
        };
        let keywords = ["WHY:", "SAFETY:", "TODO:"];
        if keywords.iter().any(|keyword| text.contains(keyword))
            && !keywords.iter().any(|keyword| text.starts_with(keyword))
        {
            return Some(
                "Annotations containing WHY/SAFETY/TODO must strictly start with the keyword.",
            );
        }
        None
    }
}
