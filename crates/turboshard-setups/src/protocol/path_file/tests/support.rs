//! A port of the runner's path-file parsing.

/// What `AddPathFileCommand` does with a file, from `FileCommandManager.cs`.
pub struct PathRunner;

impl PathRunner {
    /// The directories prepended: `ReadAllLines`, blanks skipped, repeats last.
    pub fn parse_directories(text: &str) -> Vec<String> {
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut lines = Vec::new();
        let mut current = String::new();
        let mut characters = text.chars().peekable();
        while let Some(character) = characters.next() {
            match character {
                '\r' | '\n' => {
                    if character == '\r' && characters.peek() == Some(&'\n') {
                        characters.next();
                    }
                    lines.push(std::mem::take(&mut current));
                }
                other => current.push(other),
            }
        }
        if !current.is_empty() {
            lines.push(current);
        }
        let mut prepend: Vec<String> = Vec::new();
        for line in lines.into_iter().filter(|line| !line.is_empty()) {
            prepend.retain(|known| *known != line);
            prepend.push(line);
        }
        prepend
    }
}
