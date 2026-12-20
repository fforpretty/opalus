//! Normalize chapter bodies before Agent/import writes so the editor
//! gets readable Markdown paragraphs instead of a single squeezed blob.

/// Format chapter text for the editor: LF newlines, paragraph breaks,
/// and light prose splitting when the model (or import) omitted blank lines.
///
/// Idempotent for already well-structured Markdown. Does not rewrite
/// fenced code, lists, or headings into prose paragraphs.
pub fn format_chapter_body_for_editor(input: &str) -> String {
    let text = normalize_newlines(input);
    let text = text.trim();
    if text.is_empty() {
        return String::new();
    }

    if looks_structured_markdown(text) {
        return collapse_excess_blank_lines(text);
    }

    if text.contains("\n\n") {
        return collapse_excess_blank_lines(text);
    }

    if text.contains('\n') {
        let paragraphs: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        return paragraphs.join("\n\n");
    }

    split_dense_prose(text)
}

fn normalize_newlines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

fn collapse_excess_blank_lines(text: &str) -> String {
    let mut blocks: Vec<String> = Vec::new();
    let mut current = String::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            if !current.is_empty() {
                blocks.push(std::mem::take(&mut current));
            }
            continue;
        }
        if !current.is_empty() {
            current.push('\n');
        }
        current.push_str(line.trim_end());
    }
    if !current.is_empty() {
        blocks.push(current);
    }
    blocks.join("\n\n")
}

fn looks_structured_markdown(text: &str) -> bool {
    text.lines().any(|line| {
        let t = line.trim_start();
        t.starts_with('#')
            || t.starts_with("```")
            || t.starts_with('>')
            || t.starts_with("- ")
            || t.starts_with("* ")
            || t.starts_with("+ ")
            || is_numbered_list_marker(t)
    })
}

fn is_numbered_list_marker(line: &str) -> bool {
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    i > 0 && i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1] == b' '
}

fn is_cjk(c: char) -> bool {
    matches!(c,
        '\u{4E00}'..='\u{9FFF}'
        | '\u{3400}'..='\u{4DBF}'
        | '\u{F900}'..='\u{FAFF}'
        | '\u{3000}'..='\u{303F}'
        | '\u{FF00}'..='\u{FFEF}'
    )
}

fn split_dense_prose(text: &str) -> String {
    let sentences = split_sentences(text);
    if sentences.len() <= 1 {
        return text.to_string();
    }

    let cjk = text.chars().filter(|c| is_cjk(*c)).count();
    let total = text.chars().count().max(1);
    // Chinese fiction often reads best one sentence per paragraph;
    // Latin prose keeps pairs to avoid a choppy look.
    let per_para = if cjk * 2 >= total { 1 } else { 2 };

    sentences
        .chunks(per_para)
        .map(|chunk| {
            if per_para == 1 {
                chunk.concat()
            } else {
                // Latin pairs: restore the space that sentence-split trimmed away.
                chunk.join(" ")
            }
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn split_sentences(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut buf = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        buf.push(c);

        let end = matches!(c, '。' | '！' | '？' | '…' | '；')
            || (matches!(c, '.' | '!' | '?') && latin_sentence_end(&chars, i));

        if end {
            // Keep trailing closing quotes with the sentence.
            while i + 1 < chars.len() && is_closing_quote(chars[i + 1]) {
                i += 1;
                buf.push(chars[i]);
            }
            let trimmed = buf.trim();
            if !trimmed.is_empty() {
                out.push(trimmed.to_string());
            }
            buf.clear();
        }
        i += 1;
    }
    let trimmed = buf.trim();
    if !trimmed.is_empty() {
        out.push(trimmed.to_string());
    }
    out
}

fn is_closing_quote(c: char) -> bool {
    matches!(c, '"' | '\'' | '”' | '’' | '」' | '』' | '）' | ')')
}

/// True when `.` / `!` / `?` looks like a Latin sentence end (space + capital or EOS).
fn latin_sentence_end(chars: &[char], i: usize) -> bool {
    let next = chars.get(i + 1).copied();
    match next {
        None => true,
        Some(n) if n.is_whitespace() => {
            // Skip whitespace; require a capital letter or end.
            let mut j = i + 2;
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            j >= chars.len() || chars[j].is_uppercase() || is_cjk(chars[j])
        }
        Some(n) if is_closing_quote(n) => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squeezes_single_newlines_into_paragraphs() {
        let input = "第一段文字。\n第二段文字。\n第三段。";
        assert_eq!(
            format_chapter_body_for_editor(input),
            "第一段文字。\n\n第二段文字。\n\n第三段。"
        );
    }

    #[test]
    fn splits_dense_cjk_blob_by_sentence() {
        let input = "天色渐暗。风从巷口吹来。她停住了脚步。";
        assert_eq!(
            format_chapter_body_for_editor(input),
            "天色渐暗。\n\n风从巷口吹来。\n\n她停住了脚步。"
        );
    }

    #[test]
    fn splits_dense_latin_in_pairs() {
        let input = "Hello world. Another line. Third one. Fourth remains.";
        assert_eq!(
            format_chapter_body_for_editor(input),
            "Hello world. Another line.\n\nThird one. Fourth remains."
        );
    }

    #[test]
    fn preserves_existing_blank_lines() {
        let input = "一段。\n\n二段。";
        assert_eq!(format_chapter_body_for_editor(input), "一段。\n\n二段。");
    }

    #[test]
    fn preserves_markdown_lists() {
        let input = "要点：\n- 甲\n- 乙\n- 丙";
        assert_eq!(format_chapter_body_for_editor(input), "要点：\n- 甲\n- 乙\n- 丙");
    }

    #[test]
    fn preserves_headings() {
        let input = "# 标题\n正文一行";
        assert_eq!(format_chapter_body_for_editor(input), "# 标题\n正文一行");
    }

    #[test]
    fn normalizes_crlf_and_trims() {
        let input = "  甲。\r\n乙。  ";
        assert_eq!(format_chapter_body_for_editor(input), "甲。\n\n乙。");
    }

    #[test]
    fn idempotent_on_formatted_output() {
        let once = format_chapter_body_for_editor("天色渐暗。风从巷口吹来。");
        let twice = format_chapter_body_for_editor(&once);
        assert_eq!(once, twice);
    }
}
