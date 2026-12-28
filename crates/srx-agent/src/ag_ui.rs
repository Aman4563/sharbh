//! Pure-Rust Agent-User Interaction (`AG-UI`) SSE event codec with secret scrubbing (`ADR-0035`).

use serde::{Deserialize, Serialize};
use serde_json::Value;
use srx_kernel::mcp_wire::{MAX_JSON_NESTING_DEPTH, check_json_depth, precheck_json_depth};
use srx_policy::{LinearSecretMatcher, SecretMatcher};

/// Maximum serialized byte cap per AG-UI SSE event (`256 KiB`).
pub const MAX_AG_UI_EVENT_BYTES: usize = 256 * 1024;

/// Core AG-UI lifecycle, text, tool-call, and state-delta SSE events.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "SCREAMING_SNAKE_CASE")]
pub enum AgUiEvent {
    RunStarted {
        thread_id: String,
        run_id: String,
    },
    RunFinished {
        thread_id: String,
        run_id: String,
    },
    RunError {
        message: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        code: Option<String>,
    },
    TextMessageStart {
        message_id: String,
        role: String,
    },
    TextMessageContent {
        message_id: String,
        delta: String,
    },
    TextMessageEnd {
        message_id: String,
    },
    ToolCallStart {
        tool_call_id: String,
        tool_call_name: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parent_message_id: Option<String>,
    },
    ToolCallArgs {
        tool_call_id: String,
        delta: String,
    },
    ToolCallEnd {
        tool_call_id: String,
    },
    StateDelta {
        delta: Vec<Value>,
    },
}

fn scrub_value_in_place(value: &mut Value, matcher: &LinearSecretMatcher) {
    let mut stack: Vec<(&mut Value, usize)> = vec![(value, 0)];
    while let Some((node, depth)) = stack.pop() {
        if depth > MAX_JSON_NESTING_DEPTH {
            *node = Value::String("[REDACTED_SECRET]".to_owned());
            continue;
        }
        match node {
            Value::String(s) => {
                let (clean, hits) = matcher.redact(s);
                if hits > 0 {
                    *s = clean;
                }
            }
            Value::Array(items) => {
                for item in items {
                    stack.push((item, depth + 1));
                }
            }
            Value::Object(map) => {
                for v in map.values_mut() {
                    stack.push((v, depth + 1));
                }
            }
            _ => {}
        }
    }
}

/// Encodes one [`AgUiEvent`] as a secret-scrubbed SSE `data: <json>\n\n` frame.
pub fn encode_ag_ui_sse_frame(event: &AgUiEvent) -> Result<String, String> {
    let mut val = serde_json::to_value(event).map_err(|e| format!("AG-UI encode failed: {e}"))?;
    check_json_depth(&val, MAX_JSON_NESTING_DEPTH)?;
    let matcher = LinearSecretMatcher::new();
    scrub_value_in_place(&mut val, &matcher);
    let json = serde_json::to_string(&val).map_err(|e| format!("AG-UI serialize failed: {e}"))?;
    if json.len() > MAX_AG_UI_EVENT_BYTES {
        return Err(format!(
            "AG-UI event exceeds {MAX_AG_UI_EVENT_BYTES} byte cap"
        ));
    }
    Ok(format!("data: {json}\n\n"))
}

/// Decodes one AG-UI SSE `data:` frame with bounded size and JSON nesting checks.
pub fn decode_ag_ui_sse_frame(raw: &str) -> Result<AgUiEvent, String> {
    if raw.len() > MAX_AG_UI_EVENT_BYTES + 16 {
        return Err(format!(
            "AG-UI SSE frame exceeds {MAX_AG_UI_EVENT_BYTES} byte cap"
        ));
    }
    let payload = raw
        .lines()
        .find_map(|line| line.strip_prefix("data:"))
        .map(str::trim)
        .ok_or_else(|| "AG-UI SSE frame missing data: line".to_owned())?;
    if payload.is_empty() || payload.len() > MAX_AG_UI_EVENT_BYTES {
        return Err("AG-UI SSE payload empty or exceeds cap".to_owned());
    }
    precheck_json_depth(payload.as_bytes(), MAX_JSON_NESTING_DEPTH)?;
    serde_json::from_str(payload).map_err(|e| format!("invalid AG-UI event JSON: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn encodes_decodes_lifecycle_and_scrubs_secrets() -> Result<(), Box<dyn std::error::Error>> {
        let fake_secret = format!("{}{}", "sk-", "proj-1234567890abcdefghij1234567890");
        let events = vec![
            AgUiEvent::RunStarted {
                thread_id: "t-1".to_owned(),
                run_id: "r-1".to_owned(),
            },
            AgUiEvent::TextMessageStart {
                message_id: "m-1".to_owned(),
                role: "assistant".to_owned(),
            },
            AgUiEvent::TextMessageContent {
                message_id: "m-1".to_owned(),
                delta: format!("key={fake_secret}"),
            },
            AgUiEvent::ToolCallStart {
                tool_call_id: "tc-1".to_owned(),
                tool_call_name: "read_file".to_owned(),
                parent_message_id: Some("m-1".to_owned()),
            },
            AgUiEvent::ToolCallArgs {
                tool_call_id: "tc-1".to_owned(),
                delta: format!("{{\"k\":\"{fake_secret}\"}}"),
            },
            AgUiEvent::ToolCallEnd {
                tool_call_id: "tc-1".to_owned(),
            },
            AgUiEvent::StateDelta {
                delta: vec![json!({ "op": "replace", "path": "/step", "value": 2 })],
            },
            AgUiEvent::RunError {
                message: format!("failed {fake_secret}"),
                code: Some("E_FAIL".to_owned()),
            },
            AgUiEvent::RunFinished {
                thread_id: "t-1".to_owned(),
                run_id: "r-1".to_owned(),
            },
        ];

        for ev in events {
            let sse = encode_ag_ui_sse_frame(&ev)?;
            assert!(sse.starts_with("data: "));
            assert!(sse.ends_with("\n\n"));
            assert!(!sse.contains(&fake_secret));
            let decoded = decode_ag_ui_sse_frame(&sse)?;
            match (&ev, &decoded) {
                (
                    AgUiEvent::TextMessageContent { .. },
                    AgUiEvent::TextMessageContent { delta, .. },
                ) => {
                    assert!(!delta.contains(&fake_secret));
                }
                (AgUiEvent::ToolCallArgs { .. }, AgUiEvent::ToolCallArgs { delta, .. }) => {
                    assert!(!delta.contains(&fake_secret));
                }
                (AgUiEvent::RunError { .. }, AgUiEvent::RunError { message, .. }) => {
                    assert!(!message.contains(&fake_secret));
                }
                _ => assert_eq!(decoded, ev),
            }
        }
        Ok(())
    }

    #[test]
    fn rejects_deeply_nested_ag_ui_frame() {
        let deep = format!(
            "data: {}1{}\n\n",
            "[".repeat(MAX_JSON_NESTING_DEPTH + 4),
            "]".repeat(MAX_JSON_NESTING_DEPTH + 4)
        );
        assert!(decode_ag_ui_sse_frame(&deep).is_err());
    }
}
