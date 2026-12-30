use std::fs;

use anyhow::{Result, ensure};

use crate::shell::{read, root};

const ALLOWED_PREFIXES: [&str; 2] = ["// WHY: ", "// swift-tools-version:"];

pub fn check() -> Result<()> {
    let files = read(
        ".",
        "git ls-files --cached --others --exclude-standard '*.rs' '*.swift' '*.kt' '*.kts'",
    )?;
    let mut violations = Vec::new();
    for file in files.lines() {
        let path = root().join(file);
        if path.exists() {
            let source = fs::read_to_string(path)?;
            violations.extend(
                forbidden_comments(&source)
                    .into_iter()
                    .map(|(line, comment)| format!("{file}:{line}: {comment}")),
            );
        }
    }
    ensure!(
        violations.is_empty(),
        "delete these comments or make the code say it (see AGENTS.md):\n{}",
        violations.join("\n")
    );
    Ok(())
}

fn forbidden_comments(source: &str) -> Vec<(usize, &str)> {
    let mut comments = Vec::new();
    let mut rest = source;
    while let Some(character) = rest.chars().next() {
        let length = token_length(rest, character);
        let (token, after) = rest.split_at(length);
        let is_comment = token.starts_with("//") || token.starts_with("/*");
        if is_comment
            && !ALLOWED_PREFIXES
                .iter()
                .any(|prefix| token.starts_with(prefix))
        {
            let consumed = source.len() - rest.len();
            let line = source
                .bytes()
                .take(consumed)
                .filter(|byte| *byte == b'\n')
                .count()
                + 1;
            comments.push((line, token.lines().next().unwrap_or_default()));
        }
        rest = after;
    }
    comments
}

fn token_length(rest: &str, first: char) -> usize {
    if rest.starts_with("//") {
        rest.find('\n').unwrap_or(rest.len())
    } else if rest.starts_with("/*") {
        rest.find("*/").map_or(rest.len(), |end| end + 2)
    } else if rest.starts_with("'\"'") {
        3
    } else if first == '"' {
        string_length(rest)
    } else {
        first.len_utf8()
    }
}

fn string_length(rest: &str) -> usize {
    let mut escaped = false;
    for (index, character) in rest.char_indices().skip(1) {
        match character {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return index + 1,
            _ => {}
        }
    }
    rest.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_comment_style_and_ignores_strings() {
        let source = concat!(
            "let url = \"https://example.com\"; // note\n",
            "/// docs\n",
            "let quote = '\"'; /* block\n */\n",
            "let escaped = \"\\\" // text\";\n",
            "// WHY: allowed\n",
        );
        assert_eq!(
            forbidden_comments(source),
            [(1, "// note"), (2, "/// docs"), (3, "/* block")]
        );
    }
}
