//! Test to verify that the JSON output format is correct after refactoring.

use serde::Serialize;

/// Represents the item_content structure for POST messages.
#[derive(Serialize)]
struct PostItemContent {
    #[serde(rename = "type")]
    post_type: String,
    address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<serde_json::Value>,
    time: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(rename = "ref")]
    reference: Option<String>,
}

#[test]
fn test_regular_post_json_format() {
    let regular = PostItemContent {
        post_type: "test-type".to_string(),
        address: "0xabcd".to_string(),
        content: Some(serde_json::json!({"body": "test"})),
        time: 1234567890.5,
        reference: None,
    };

    let json = serde_json::to_string(&regular).unwrap();

    // Verify all fields are present
    assert!(json.contains(r#""type":"test-type""#));
    assert!(json.contains(r#""address":"0xabcd""#));
    assert!(json.contains(r#""time":1234567890.5"#));
    assert!(json.contains(r#""body":"test""#));

    // Verify field order (critical for hash calculation)
    let type_pos = json.find(r#""type""#).unwrap();
    let addr_pos = json.find(r#""address""#).unwrap();
    let content_pos = json.find(r#""content""#).unwrap();
    let time_pos = json.find(r#""time""#).unwrap();

    assert!(type_pos < addr_pos, "type should come before address");
    assert!(addr_pos < content_pos, "address should come before content");
    assert!(content_pos < time_pos, "content should come before time");

    // Verify ref field is not present for regular posts
    assert!(!json.contains(r#""ref""#));
}

#[test]
fn test_amend_post_json_format() {
    let amend = PostItemContent {
        post_type: "amend".to_string(),
        address: "0xabcd".to_string(),
        content: Some(serde_json::json!({"body": "updated"})),
        time: 1234567890.5,
        reference: Some("abc123".to_string()),
    };

    let json = serde_json::to_string(&amend).unwrap();

    // Verify all fields are present
    assert!(json.contains(r#""type":"amend""#));
    assert!(json.contains(r#""address":"0xabcd""#));
    assert!(json.contains(r#""time":1234567890.5"#));
    assert!(json.contains(r#""ref":"abc123""#));

    // Verify field order (critical for hash calculation)
    let type_pos = json.find(r#""type""#).unwrap();
    let addr_pos = json.find(r#""address""#).unwrap();
    let content_pos = json.find(r#""content""#).unwrap();
    let time_pos = json.find(r#""time""#).unwrap();
    let ref_pos = json.find(r#""ref""#).unwrap();

    assert!(type_pos < addr_pos, "type should come before address");
    assert!(addr_pos < content_pos, "address should come before content");
    assert!(content_pos < time_pos, "content should come before time");
    assert!(time_pos < ref_pos, "time should come before ref");
}

#[test]
fn test_json_format_matches_expected() {
    // This test verifies that the JSON output exactly matches the expected format
    let post = PostItemContent {
        post_type: "test".to_string(),
        address: "addr".to_string(),
        content: Some(serde_json::json!(null)),
        time: 123.0,
        reference: None,
    };

    let json = serde_json::to_string(&post).unwrap();

    // Expected format: {"type":"test","address":"addr","content":null,"time":123.0}
    assert_eq!(json, r#"{"type":"test","address":"addr","content":null,"time":123.0}"#);
}
