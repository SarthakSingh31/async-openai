#![cfg(feature = "response-types")]

use async_openai::types::responses::IncompleteDetails;
use serde_json::json;

#[test]
fn incomplete_details_reads_refusal_category() {
    let declined: IncompleteDetails = serde_json::from_value(json!({
        "reason": "content_filter",
        "category": "frontier_llm",
        "explanation": "x"
    }))
    .expect("deserialize a refusal");
    assert_eq!(declined.reason, "content_filter");
    assert_eq!(declined.category.as_deref(), Some("frontier_llm"));
    assert_eq!(declined.explanation.as_deref(), Some("x"));

    let cut_short: IncompleteDetails =
        serde_json::from_value(json!({ "reason": "max_output_tokens" }))
            .expect("deserialize an output limit");
    assert_eq!(cut_short.category, None);
    assert_eq!(cut_short.explanation, None);
    assert_eq!(
        serde_json::to_value(&cut_short).unwrap(),
        json!({ "reason": "max_output_tokens" })
    );
}
