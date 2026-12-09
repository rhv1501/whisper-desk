//! Automatic text formatting, disfluency removal, and self-correction (`TextProcessor`).

#[derive(Debug, Clone, Copy)]
pub struct TextProcessingOptions {
    pub remove_fillers: bool,
    pub smart_self_correction: bool,
}

impl Default for TextProcessingOptions {
    fn default() -> Self {
        Self {
            remove_fillers: true,
            smart_self_correction: true,
        }
    }
}

pub struct TextProcessor;

impl TextProcessor {
    pub fn format(input: &str) -> String {
        Self::process(input, TextProcessingOptions::default())
    }

    pub fn process(input: &str, opts: TextProcessingOptions) -> String {
        let mut text = input.trim().to_string();
        if text.is_empty() {
            return String::new();
        }

        if opts.remove_fillers {
            text = remove_filler_words(&text);
            text = remove_parenthetical_discourse_fillers(&text);
            text = collapse_stutter_repetitions(&text);
        }

        if opts.smart_self_correction {
            text = resolve_self_corrections(&text);
        }

        cleanup_whitespace_and_punctuation(&text)
    }
}

fn is_filler_token(raw: &str) -> bool {
    let trimmed = raw
        .trim_matches(|c: char| !c.is_alphanumeric())
        .to_ascii_lowercase();
    if trimmed.is_empty() {
        return false;
    }

    if matches!(
        trimmed.as_str(),
        "um" | "uh" | "er" | "erm" | "ah" | "hm" | "hmm" | "mhm" | "uhh" | "umm" | "uhm"
    ) {
        return true;
    }

    // Elongated vocal hesitations: "aah", "aaah", "aaa", "uhhh", "ummm", "hmmm", "err"
    let bytes = trimmed.as_bytes();
    if bytes.len() >= 3 && bytes.iter().all(|&b| b == b'a') {
        return true;
    }
    if trimmed.starts_with("uh") && trimmed[2..].bytes().all(|b| b == b'h') {
        return true;
    }
    if trimmed.starts_with("um") && trimmed[2..].bytes().all(|b| b == b'm') {
        return true;
    }
    if trimmed.starts_with("aa") && trimmed[2..].bytes().all(|b| b == b'a' || b == b'h') {
        return true;
    }
    if trimmed.starts_with("hm") && trimmed[2..].bytes().all(|b| b == b'm') {
        return true;
    }
    false
}

fn remove_filler_words(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for line in input.split('\n') {
        if !out.is_empty() {
            out.push('\n');
        }
        let kept: Vec<&str> = line
            .split_whitespace()
            .filter(|token| !is_filler_token(token))
            .collect();
        out.push_str(&kept.join(" "));
    }
    out
}

fn remove_parenthetical_discourse_fillers(input: &str) -> String {
    // Only strip discourse markers when clearly parenthetical (comma-bounded) so
    // valid uses like "I like coffee" or "do you know" are never touched.
    let mut out = input.to_string();
    for phrase in [", you know,", ", like,", ", sort of,", ", kind of,"] {
        out = replace_case_insensitive_literal(&out, phrase, ",");
    }
    for prefix in ["You know, ", "you know, "] {
        if let Some(rest) = out.strip_prefix(prefix) {
            out = rest.to_string();
        }
    }
    out
}

fn replace_case_insensitive_literal(text: &str, needle: &str, replacement: &str) -> String {
    let lower = text.to_lowercase();
    let lower_needle = needle.to_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while let Some(pos) = lower[i..].find(&lower_needle) {
        let start = i + pos;
        out.push_str(&text[i..start]);
        out.push_str(replacement);
        i = start + lower_needle.len();
    }
    out.push_str(&text[i..]);
    out
}

fn collapse_stutter_repetitions(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for line in input.split('\n') {
        if !out.is_empty() {
            out.push('\n');
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let mut kept: Vec<&str> = Vec::with_capacity(tokens.len());

        for token in tokens {
            let norm_cur = token
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_ascii_lowercase();
            let is_dup = if let Some(prev) = kept.last() {
                let norm_prev = prev
                    .trim_matches(|c: char| !c.is_alphanumeric())
                    .to_ascii_lowercase();
                !norm_cur.is_empty()
                    && norm_cur == norm_prev
                    // Preserve grammatical "that that" / "had had" and emphatic "no, no".
                    && !matches!(norm_cur.as_str(), "that" | "had" | "no" | "yes" | "very")
                    // Do not collapse across sentence-ending punctuation.
                    && !prev.ends_with(['.', '!', '?'])
            } else {
                false
            };

            if is_dup {
                // Keep any trailing punctuation from the second token if needed.
                continue;
            }
            kept.push(token);
        }
        out.push_str(&kept.join(" "));
    }
    out
}

fn resolve_self_corrections(input: &str) -> String {
    // Ordered longest-first so multi-word triggers match before single words.
    // Note: "sorry" alone is only matched when preceded by punctuation/pause or "oh"/"no"
    // so normal phrases like "I am sorry to hear that" are never altered.
    const TRIGGERS: &[&str] = &[
        "oh, sorry, no",
        "oh sorry, no",
        "oh, sorry no",
        "oh sorry no",
        "oh, wait, no",
        "oh wait no",
        "wait, no",
        "wait no",
        "sorry, no",
        "sorry no",
        "no, wait",
        "no wait",
        "oh, sorry",
        "oh sorry",
        "oh, wait",
        "actually, no",
        "actually no",
        "scratch that",
        "i mean",
    ];

    let mut current = input.to_string();
    for _ in 0..4 {
        let lower = current.to_lowercase();
        let mut matched: Option<(usize, usize)> = None;

        for trigger in TRIGGERS {
            if let Some(pos) = find_whole_phrase(&lower, trigger) {
                matched = Some((pos, pos + trigger.len()));
                break;
            }
        }

        // Also match ", sorry," or ", actually," as mid-sentence corrections.
        if matched.is_none() {
            for word in [", sorry,", ", actually,"] {
                if let Some(pos) = lower.find(word) {
                    matched = Some((pos, pos + word.len()));
                    break;
                }
            }
        }

        let Some((trig_start, trig_end)) = matched else {
            break;
        };

        let before = current[..trig_start]
            .trim_end_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '.'));
        let after = current[trig_end..]
            .trim_start_matches(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | '.'));

        if before.is_empty() || after.is_empty() {
            break;
        }

        current = merge_correction(before, after);
    }

    current
}

fn find_whole_phrase(lower: &str, phrase: &str) -> Option<usize> {
    let mut offset = 0;
    while let Some(rel) = lower[offset..].find(phrase) {
        let start = offset + rel;
        let end = start + phrase.len();
        let left_ok = start == 0
            || !lower[..start]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric());
        let right_ok = end == lower.len()
            || !lower[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_alphanumeric());
        if left_ok && right_ok {
            return Some(start);
        }
        offset = end;
    }
    None
}

fn merge_correction(before: &str, after: &str) -> String {
    let before_words: Vec<&str> = before.split_whitespace().collect();
    let after_words: Vec<&str> = after.split_whitespace().collect();

    if after_words.is_empty() {
        return before.to_string();
    }

    // Pattern 1: Pronoun + copula restart, e.g. "the party is at 5 pm" + "it is at 6pm"
    let after_lower: Vec<String> = after_words.iter().map(|w| w.to_lowercase()).collect();
    let pronoun_copula_len = if after_lower.len() >= 2
        && matches!(after_lower[0].as_str(), "it" | "that" | "he" | "she" | "they" | "we")
        && matches!(after_lower[1].as_str(), "is" | "was" | "are" | "were" | "will")
    {
        Some(2)
    } else if !after_lower.is_empty()
        && matches!(
            after_lower[0].as_str(),
            "it's" | "that's" | "he's" | "she's" | "they're" | "we're"
        )
    {
        Some(1)
    } else {
        None
    };

    if let Some(skip) = pronoun_copula_len {
        let rest_after = &after_words[skip..];
        if !rest_after.is_empty() {
            let anchor = rest_after[0].to_lowercase();
            if let Some(pos) = before_words
                .iter()
                .rposition(|w| w.to_lowercase() == anchor)
            {
                let prefix = before_words[..pos].join(" ");
                let suffix = rest_after.join(" ");
                return if prefix.is_empty() {
                    suffix
                } else {
                    format!("{prefix} {suffix}")
                };
            }
            if let Some(pos) = before_words.iter().rposition(|w| {
                matches!(w.to_lowercase().as_str(), "is" | "was" | "are" | "were")
            }) {
                let prefix = before_words[..=pos].join(" ");
                let suffix = rest_after.join(" ");
                return format!("{prefix} {suffix}");
            }
        }
    }

    // Pattern 2: Overlapping leading word (e.g. "call John" + "call Sarah", or "at 5 pm" + "at 6 pm")
    let first_after = after_words[0].to_lowercase();
    if let Some(pos) = before_words
        .iter()
        .rposition(|w| w.to_lowercase() == first_after)
    {
        if before_words.len() - pos <= after_words.len() + 2 {
            let prefix = before_words[..pos].join(" ");
            let suffix = after_words.join(" ");
            return if prefix.is_empty() {
                suffix
            } else {
                format!("{prefix} {suffix}")
            };
        }
    }

    // Pattern 3: Replace the trailing N words in `before` with `after`
    let replace_count = after_words.len().min(before_words.len());
    let prefix = before_words[..before_words.len() - replace_count].join(" ");
    let suffix = after_words.join(" ");
    if prefix.is_empty() {
        suffix
    } else {
        format!("{prefix} {suffix}")
    }
}

fn cleanup_whitespace_and_punctuation(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return String::new();
    }

    let mut out = String::with_capacity(trimmed.len());
    let mut prev_space = false;
    for ch in trimmed.chars() {
        if ch == '\n' {
            while out.ends_with(' ') {
                out.pop();
            }
            out.push('\n');
            prev_space = false;
        } else if ch.is_whitespace() {
            if !prev_space && !out.ends_with('\n') {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }

    for punct in [" .", " ,", " ?", " !", " :", " ;"] {
        out = out.replace(punct, &punct[1..]);
    }
    while out.contains(",,") {
        out = out.replace(",,", ",");
    }
    out = out.trim_start_matches([',', ';']).trim().to_string();

    // Capitalize standalone "i" and sentence starts (start of text, or after '.', '!', '?', '\n').
    let mut result = String::with_capacity(out.len());
    let mut cap_next = true;
    let chars: Vec<char> = out.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        if cap_next && ch.is_alphabetic() {
            for upper in ch.to_uppercase() {
                result.push(upper);
            }
            cap_next = false;
        } else if ch == 'i'
            && (idx == 0 || !chars[idx - 1].is_alphanumeric())
            && (idx + 1 == chars.len() || !chars[idx + 1].is_alphanumeric())
        {
            result.push('I');
        } else {
            result.push(ch);
            if ch == '\n'
                || (matches!(ch, '.' | '!' | '?')
                    && chars.get(idx + 1).is_none_or(|next| next.is_whitespace()))
            {
                cap_next = true;
            } else if !ch.is_whitespace() {
                cap_next = false;
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cleans_spacing_and_capitalizes() {
        assert_eq!(
            TextProcessor::format("  hello   world , how are you ?  "),
            "Hello world, how are you?"
        );
    }

    #[test]
    fn preserves_newlines() {
        assert_eq!(
            TextProcessor::format("line one \n line two"),
            "Line one\nLine two"
        );
    }

    #[test]
    fn removes_fillers_without_breaking_real_words() {
        assert_eq!(
            TextProcessor::format("um, aah the umbrella is aaa awesome uhh today"),
            "The umbrella is awesome today"
        );
    }

    #[test]
    fn collapses_stutters_and_discourse_fillers() {
        assert_eq!(
            TextProcessor::format("You know, I I went to, like, the the store when i saw it"),
            "I went to, the store when I saw it"
        );
    }

    #[test]
    fn resolves_party_time_self_correction() {
        assert_eq!(
            TextProcessor::format("the party is at 5 pm oh sorry no it is at 6pm"),
            "The party is at 6pm"
        );
        assert_eq!(
            TextProcessor::format("The party is at 5 p.m. Oh, sorry, no, it is at 6 p.m."),
            "The party is at 6 p.m."
        );
    }

    #[test]
    fn resolves_short_phrase_self_correction() {
        assert_eq!(
            TextProcessor::format("meet on Monday, I mean Tuesday"),
            "Meet on Tuesday"
        );
        assert_eq!(
            TextProcessor::format("send it to John, actually, Sarah"),
            "Send it to Sarah"
        );
    }

    #[test]
    fn preserves_normal_apology_sentence() {
        assert_eq!(
            TextProcessor::format("I am sorry to hear that"),
            "I am sorry to hear that"
        );
    }
}
