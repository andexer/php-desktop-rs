use super::security::resolve_within_sandbox;
use super::CompletionResult;
use std::fs;
use std::path::Path;

/*
 * Autocompletado de comandos y rutas dentro del sandbox con tecla Tab (SRP).
 */
pub(super) fn complete_in_sandbox(root: &Path, cwd: &Path, current_input: &str) -> CompletionResult {
    let ends_with_space = current_input.ends_with(char::is_whitespace);
    let (prefix_before_token, token) = if ends_with_space {
        (current_input, "")
    } else if let Some(idx) = current_input.rfind(char::is_whitespace) {
        (&current_input[..=idx], &current_input[idx + 1..])
    } else {
        ("", current_input)
    };

    let is_first_token = prefix_before_token.trim().is_empty() && !token.contains('/');
    let mut matches: Vec<String> = Vec::new();

    if is_first_token {
        for builtin in [
            "pwd", "ls", "cd", "clear", "help", "php", "services", "./services",
        ] {
            if builtin.starts_with(token) {
                matches.push(builtin.to_string());
            }
        }
    }

    let (dir_part, name_prefix) = match token.rfind('/') {
        Some(pos) => (&token[..=pos], &token[pos + 1..]),
        None => ("", token),
    };

    let search_dir = if dir_part.is_empty() {
        Ok(cwd.to_path_buf())
    } else {
        resolve_within_sandbox(root, cwd, dir_part)
    };

    if let Ok(dir) = search_dir {
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let file_name = entry.file_name().to_string_lossy().to_string();
                if file_name.starts_with(name_prefix) {
                    let mut candidate = format!("{}{}", dir_part, file_name);
                    if entry.path().is_dir() {
                        candidate.push('/');
                    }
                    if !matches.contains(&candidate) {
                        matches.push(candidate);
                    }
                }
            }
        }
    }

    matches.sort();
    if matches.is_empty() {
        return CompletionResult::None;
    }

    if matches.len() == 1 {
        let only = &matches[0];
        let suffix = if only.ends_with('/') { "" } else { " " };
        return CompletionResult::Completed(format!("{}{}{}", prefix_before_token, only, suffix));
    }

    let lcp = longest_common_prefix(&matches);
    CompletionResult::Multiple {
        updated_input: format!("{}{}", prefix_before_token, lcp),
        candidates: matches,
    }
}

fn longest_common_prefix(items: &[String]) -> String {
    let Some(first) = items.first() else {
        return String::new();
    };
    let mut prefix: Vec<char> = first.chars().collect();
    for item in &items[1..] {
        let chars: Vec<char> = item.chars().collect();
        let mut len = 0;
        while len < prefix.len() && len < chars.len() && prefix[len] == chars[len] {
            len += 1;
        }
        prefix.truncate(len);
    }
    prefix.into_iter().collect()
}
