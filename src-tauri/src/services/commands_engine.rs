//! Voice command parsing (`CommandEngine`).

pub struct CommandEngine;

impl CommandEngine {
    pub fn apply(input: &str, enabled: bool) -> String {
        if !enabled || input.trim().is_empty() {
            return input.to_string();
        }

        let rules = [
            ("new paragraph", "\n\n"),
            ("new line", "\n"),
            ("question mark", "?"),
            ("exclamation mark", "!"),
            ("exclamation point", "!"),
        ];

        let mut result = input.to_string();
        for (phrase, replacement) in rules {
            result = replace_case_insensitive_phrase(&result, phrase, replacement);
        }
        result
    }
}

fn replace_case_insensitive_phrase(text: &str, phrase: &str, replacement: &str) -> String {
    let lower_text = text.to_lowercase();
    let lower_phrase = phrase.to_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;

    while let Some(pos) = lower_text[i..].find(&lower_phrase) {
        let abs_start = i + pos;
        let abs_end = abs_start + lower_phrase.len();

        let left_ok = abs_start == 0
            || !text[..abs_start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric());
        let right_ok = abs_end == text.len()
            || !text[abs_end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric());

        if left_ok && right_ok {
            out.push_str(&text[i..abs_start]);
            out.push_str(replacement);
            // Skip optional trailing punctuation right after the spoken command.
            let mut next_i = abs_end;
            if text[next_i..].starts_with('.') || text[next_i..].starts_with(',') {
                next_i += 1;
            }
            i = next_i;
        } else {
            out.push_str(&text[i..abs_end]);
            i = abs_end;
        }
    }
    out.push_str(&text[i..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_voice_commands() {
        let out = CommandEngine::apply("Hello new line world new paragraph test", true);
        assert_eq!(out, "Hello \n world \n\n test");
    }

    #[test]
    fn respects_disabled_flag() {
        let input = "Hello new line world";
        assert_eq!(CommandEngine::apply(input, false), input);
    }
}
