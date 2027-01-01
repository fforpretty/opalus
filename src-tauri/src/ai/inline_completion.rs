//! Manual inline continuation (Copilot Phase 1.2).
//!
//! Uses the enabled OpenAI-compatible provider + keyring only.
//! No Agent Runtime, tools, or project search.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use serde::{Deserialize, Serialize};

use crate::ai::openai_compatible::{
    ChatCompletionRequest, ChatCompletionsClient, ChatMessage, ChatRole,
};
use crate::commands::db_lock::lock_db;
use crate::db::Db;
use crate::diagnostics::{self, DiagEvent, TARGET_AI};
use crate::error::AppError;
use crate::services::ai_provider_config_service;
use crate::services::credential_store::{map_credential_error, CredentialPort};

const INLINE_TEMPERATURE: f64 = 0.6;
const INLINE_MAX_TOKENS: u32 = 192;

/// Soft caps matching the frontend context window (Unicode scalars).
pub const MAX_PREFIX_CHARS: usize = 1_500;
pub const MAX_SUFFIX_CHARS: usize = 400;
pub const MAX_CHAPTER_TITLE_CHARS: usize = 200;
pub const MAX_REQUEST_ID_CHARS: usize = 128;

/// Marks the caret insertion point inside the manuscript excerpt.
pub const CARET_MARKER: &str = "⟦CARET⟧";

const SYSTEM_PROMPT: &str = r#"You are a fiction continuation assistant inside a local writing app.

Rules:
- Continue the manuscript only. Do not explain, summarize, critique, or ask questions.
- The user message contains manuscript text with a single insertion marker ⟦CARET⟧. Generate ONLY the new prose that belongs at that marker.
- Never output the marker ⟦CARET⟧ itself.
- Never repeat, echo, or rewrite text that already appears before ⟦CARET⟧. Your first characters must be NEW prose.
- Text after ⟦CARET⟧ (if any) must stay untouched: do not repeat, contradict, or overwrite it; join into it naturally.
- Keep the original language, person, tense, narrative viewpoint, and prose style.
- Do not introduce major plot twists or change established characters, relationships, or facts.
- Do not output titles, headings, markdown fences, bullet lists, or lead-ins such as "续写如下" / "Here's a continuation".
- Write about 1–3 sentences of prose only.
- If there is no room for a natural continuation, output nothing."#;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InlineCompleteInput {
    pub prefix: String,
    pub suffix: String,
    /// Accepted for frontend compatibility; ignored in the prompt (Phase 2.1).
    #[serde(default)]
    pub paragraph: Option<String>,
    #[serde(default)]
    pub chapter_title: Option<String>,
    pub request_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InlineCompleteResult {
    pub request_id: String,
    pub text: String,
}

fn cancel_flags() -> &'static Mutex<HashMap<String, Arc<AtomicBool>>> {
    static FLAGS: OnceLock<Mutex<HashMap<String, Arc<AtomicBool>>>> = OnceLock::new();
    FLAGS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn lock_cancel_flags(
) -> Result<std::sync::MutexGuard<'static, HashMap<String, Arc<AtomicBool>>>, AppError> {
    cancel_flags()
        .lock()
        .map_err(|_| AppError::Internal("inline completion cancel lock poisoned".to_string()))
}

struct RequestGuard {
    request_id: String,
    cancel: Arc<AtomicBool>,
}

impl RequestGuard {
    fn register(request_id: &str) -> Result<Self, AppError> {
        let cancel = Arc::new(AtomicBool::new(false));
        {
            let mut flags = lock_cancel_flags()?;
            // Replace any prior flag for the same id (should be unique per FE generation).
            flags.insert(request_id.to_string(), Arc::clone(&cancel));
        }
        Ok(Self {
            request_id: request_id.to_string(),
            cancel,
        })
    }

    fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::SeqCst)
    }
}

impl Drop for RequestGuard {
    fn drop(&mut self) {
        if let Ok(mut flags) = cancel_flags().lock() {
            flags.remove(&self.request_id);
        }
    }
}

/// Cooperative cancel for an in-flight `ai_inline_complete` call.
pub fn cancel_inline_complete(request_id: &str) -> Result<bool, AppError> {
    let id = request_id.trim();
    if id.is_empty() {
        return Err(AppError::Validation("request_id is required".to_string()));
    }
    let flags = lock_cancel_flags()?;
    let Some(flag) = flags.get(id) else {
        return Ok(false);
    };
    flag.store(true, Ordering::SeqCst);
    Ok(true)
}

pub fn inline_complete(
    db: &Db,
    credentials: &impl CredentialPort,
    chat: &impl ChatCompletionsClient,
    input: InlineCompleteInput,
) -> Result<InlineCompleteResult, AppError> {
    let request_id = normalize_request_id(&input.request_id)?;
    // Keep text nearest the caret: tail of prefix, head of suffix.
    // `paragraph` is accepted for API compatibility but intentionally unused —
    // it usually duplicates prefix/suffix and biased the model toward rewriting.
    let _ = input.paragraph;
    let prefix = clip_prefix_window(input.prefix.trim_end(), MAX_PREFIX_CHARS);
    let suffix = clip_suffix_window(input.suffix.trim_start(), MAX_SUFFIX_CHARS);
    let chapter_title = input
        .chapter_title
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| truncate_start_chars(s, MAX_CHAPTER_TITLE_CHARS));

    if prefix.is_empty() && suffix.is_empty() {
        return Err(AppError::Validation(
            "inline completion needs writing context around the caret".to_string(),
        ));
    }

    let guard = RequestGuard::register(&request_id)?;

    let provider = {
        let conn = lock_db(db)?;
        ai_provider_config_service::get_enabled_provider_config(&conn)?.ok_or_else(|| {
            AppError::Validation("no AI provider is enabled".to_string())
        })?
    };

    let api_key = match credentials.get(&provider.id) {
        Ok(Some(key)) if !key.trim().is_empty() => key,
        Ok(Some(_)) | Ok(None) => {
            return Err(AppError::Validation(
                "API key is not configured for the enabled provider".to_string(),
            ));
        }
        Err(error) => return Err(map_credential_error(error)),
    };

    if guard.is_cancelled() {
        return Err(AppError::AiCancelled);
    }

    diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestStarted);

    let messages = build_messages(&prefix, &suffix, chapter_title.as_deref());
    let request = ChatCompletionRequest {
        base_url: provider.base_url,
        model: provider.model,
        api_key,
        messages,
        temperature: Some(INLINE_TEMPERATURE),
        max_tokens: Some(INLINE_MAX_TOKENS),
    };

    let completion = chat.complete_cancellable(&request, guard.cancel.as_ref());
    match &completion {
        Ok(_) => diagnostics::emit_info(TARGET_AI, DiagEvent::AiRequestSucceeded),
        Err(error) => diagnostics::emit_error_code(TARGET_AI, DiagEvent::AiRequestFailed, error),
    }
    let completion = completion?;

    if guard.is_cancelled() {
        return Err(AppError::AiCancelled);
    }

    let sanitized = sanitize_completion(&completion.content).ok_or(AppError::AiProtocol)?;
    let text = strip_prefix_overlap(&prefix, &sanitized).ok_or(AppError::AiProtocol)?;

    Ok(InlineCompleteResult { request_id, text })
}

fn build_messages(
    prefix: &str,
    suffix: &str,
    chapter_title: Option<&str>,
) -> Vec<ChatMessage> {
    vec![
        ChatMessage {
            role: ChatRole::System,
            content: SYSTEM_PROMPT.to_string(),
        },
        ChatMessage {
            role: ChatRole::User,
            content: build_user_message(prefix, suffix, chapter_title),
        },
    ]
}

/// Builds the user message. Exposed for snapshot tests.
pub fn build_user_message(
    prefix: &str,
    suffix: &str,
    chapter_title: Option<&str>,
) -> String {
    let mut user = String::new();
    if let Some(title) = chapter_title {
        user.push_str("Chapter title: ");
        user.push_str(title);
        user.push_str("\n\n");
    }
    user.push_str("Manuscript (insert new prose at ");
    user.push_str(CARET_MARKER);
    user.push_str("; never output the marker):\n");
    user.push_str(prefix);
    user.push_str(CARET_MARKER);
    user.push_str(suffix);
    user.push_str(
        "\n\nOutput ONLY the new prose for the insertion point. \
Do not repeat text before the marker. \
Do not repeat or replace text after the marker.",
    );
    user
}

fn normalize_request_id(raw: &str) -> Result<String, AppError> {
    let id = raw.trim();
    if id.is_empty() {
        return Err(AppError::Validation("request_id is required".to_string()));
    }
    if id.chars().count() > MAX_REQUEST_ID_CHARS {
        return Err(AppError::Validation(
            "request_id is too long".to_string(),
        ));
    }
    Ok(id.to_string())
}

fn truncate_start_chars(input: &str, max_chars: usize) -> String {
    let count = input.chars().count();
    if count <= max_chars {
        return input.to_string();
    }
    input.chars().take(max_chars).collect()
}

fn truncate_end_chars(input: &str, max_chars: usize) -> String {
    let count = input.chars().count();
    if count <= max_chars {
        return input.to_string();
    }
    input
        .chars()
        .skip(count.saturating_sub(max_chars))
        .collect()
}

fn is_context_boundary(ch: char) -> bool {
    matches!(
        ch,
        '。' | '！' | '？' | '；' | '.' | '!' | '?' | ';' | '\n'
    )
}

/// Tail window nearest the caret, optionally starting after a sentence/paragraph boundary.
fn clip_prefix_window(input: &str, max_chars: usize) -> String {
    let hard = truncate_end_chars(input, max_chars);
    if input.chars().count() <= max_chars {
        return hard;
    }
    // Drop a leading mid-sentence fragment when a boundary exists inside the window.
    for (idx, ch) in hard.char_indices() {
        if is_context_boundary(ch) {
            let start = idx + ch.len_utf8();
            if start < hard.len() {
                return hard[start..].to_string();
            }
            break;
        }
    }
    hard
}

/// Head window nearest the caret, optionally ending on a sentence/paragraph boundary.
fn clip_suffix_window(input: &str, max_chars: usize) -> String {
    let hard = truncate_start_chars(input, max_chars);
    if input.chars().count() <= max_chars {
        return hard;
    }
    let mut last_end: Option<usize> = None;
    for (idx, ch) in hard.char_indices() {
        if is_context_boundary(ch) {
            last_end = Some(idx + ch.len_utf8());
        }
    }
    match last_end {
        Some(end) if end > 0 => hard[..end].to_string(),
        _ => hard,
    }
}

/// Remove the longest suffix of `prefix` that is also a prefix of `completion`.
/// Models often echo the last few words/characters already before the caret.
pub fn strip_prefix_overlap(prefix: &str, completion: &str) -> Option<String> {
    let completion = completion.trim();
    if completion.is_empty() {
        return None;
    }
    if prefix.is_empty() {
        return Some(completion.to_string());
    }

    let pref: Vec<char> = prefix.chars().collect();
    let comp: Vec<char> = completion.chars().collect();
    let max = pref.len().min(comp.len());
    // Ignore 1-char overlaps — too easy to strip a legitimate repeated particle.
    const MIN_OVERLAP: usize = 2;
    if max < MIN_OVERLAP {
        return Some(completion.to_string());
    }

    for len in (MIN_OVERLAP..=max).rev() {
        if pref[pref.len() - len..] == comp[..len] {
            let rest: String = comp[len..].iter().collect();
            let rest = rest.trim_start();
            return if rest.is_empty() {
                None
            } else {
                Some(rest.to_string())
            };
        }
    }

    Some(completion.to_string())
}

/// Strip model chrome; `None` when nothing usable remains.
pub fn sanitize_completion(raw: &str) -> Option<String> {
    let mut text = raw.trim().to_string();
    if text.is_empty() {
        return None;
    }

    // ``` / ```lang … ```
    if let Some(rest) = text.strip_prefix("```") {
        let after_open = rest.strip_prefix('\n').unwrap_or_else(|| {
            // Optional language tag on the opening line.
            match rest.find('\n') {
                Some(idx) => &rest[idx + 1..],
                None => rest,
            }
        });
        text = match after_open.rfind("```") {
            Some(idx) => after_open[..idx].trim().to_string(),
            None => after_open.trim().to_string(),
        };
    }

    for prefix in [
        "续写如下：",
        "续写如下:",
        "续写：",
        "续写:",
        "Here's a continuation:",
        "Here is a continuation:",
        "Continuation:",
    ] {
        if let Some(rest) = text.strip_prefix(prefix) {
            text = rest.trim_start().to_string();
        }
    }

    // Models occasionally echo the caret marker.
    text = text.replace(CARET_MARKER, "");

    let text = text.trim();
    if text.is_empty() {
        None
    } else {
        Some(text.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_strips_fence_and_lead_in() {
        let raw = "```\n续写如下：夜色渐深。\n```";
        assert_eq!(sanitize_completion(raw).as_deref(), Some("夜色渐深。"));
    }

    #[test]
    fn sanitize_rejects_blank() {
        assert_eq!(sanitize_completion("   "), None);
        assert_eq!(sanitize_completion("```\n\n```"), None);
    }

    #[test]
    fn truncate_keeps_caret_nearest_text() {
        assert_eq!(truncate_start_chars("一二三四五", 3), "一二三");
        assert_eq!(truncate_end_chars("一二三四五", 3), "三四五");
    }

    #[test]
    fn strip_prefix_overlap_removes_echoed_tail() {
        let prefix = "夜色渐深。她回头";
        let completion = "她回头，巷口那盏灯还在晃。";
        assert_eq!(
            strip_prefix_overlap(prefix, completion).as_deref(),
            Some("，巷口那盏灯还在晃。")
        );
    }

    #[test]
    fn strip_prefix_overlap_keeps_non_overlapping() {
        assert_eq!(
            strip_prefix_overlap("她回头", "，巷口那盏灯还在晃。").as_deref(),
            Some("，巷口那盏灯还在晃。")
        );
    }

    #[test]
    fn strip_prefix_overlap_rejects_pure_echo() {
        assert_eq!(strip_prefix_overlap("她回头", "她回头"), None);
    }

    #[test]
    fn user_message_has_single_caret_and_no_paragraph_section() {
        let msg = build_user_message("她回头", "，雨还在下。", Some("第一章"));
        assert!(msg.contains("Chapter title: 第一章"));
        assert!(!msg.contains("Current paragraph"));
        assert_eq!(msg.matches(CARET_MARKER).count(), 2); // instruction + body
        assert!(msg.contains(&format!("她回头{CARET_MARKER}，雨还在下。")));
        assert!(!msg.contains("Text before the cursor"));
        assert!(!msg.contains("Text after the cursor"));
    }

    #[test]
    fn user_message_empty_suffix_still_places_caret() {
        let msg = build_user_message("prefix only", "", None);
        assert!(msg.contains(&format!("prefix only{CARET_MARKER}")));
        assert!(!msg.contains("(empty)"));
    }

    #[test]
    fn user_message_english_caret_placement() {
        let msg = build_user_message("She turned back", " into the rain.", None);
        assert!(msg.contains(&format!("She turned back{CARET_MARKER} into the rain.")));
    }

    #[test]
    fn clip_prefix_respects_max_and_prefers_boundary() {
        let input = format!("{}。{}", "前".repeat(20), "后".repeat(10));
        let clipped = clip_prefix_window(&input, 15);
        assert!(clipped.chars().count() <= 15);
        // Truncation should land after the 。 when possible.
        assert!(clipped.starts_with('后'));
        // Exact substring of the original — no rewriting.
        assert!(input.contains(&clipped));
    }

    #[test]
    fn clip_suffix_respects_max_and_prefers_boundary() {
        let input = format!("{}。{}", "甲".repeat(10), "乙".repeat(20));
        let clipped = clip_suffix_window(&input, 15);
        assert!(clipped.chars().count() <= 15);
        assert!(clipped.ends_with('。') || clipped.chars().count() == 15);
    }

    #[test]
    fn sanitize_strips_echoed_caret_marker() {
        assert_eq!(
            sanitize_completion(&format!("{CARET_MARKER}夜色渐深。")).as_deref(),
            Some("夜色渐深。")
        );
    }
}
