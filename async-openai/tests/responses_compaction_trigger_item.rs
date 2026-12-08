#![cfg(feature = "response-types")]

use async_openai::types::responses::{CompactionTriggerItemParam, InputItem, Item};
use serde_json::json;

#[test]
fn compaction_trigger_round_trips_as_item() {
    let bare = json!({ "type": "compaction_trigger" });
    let item: Item = serde_json::from_value(bare.clone()).expect("deserialize a bare trigger");
    assert_eq!(
        item,
        Item::CompactionTrigger(CompactionTriggerItemParam { id: None })
    );
    assert_eq!(serde_json::to_value(&item).unwrap(), bare);

    let with_id = json!({ "type": "compaction_trigger", "id": "ct_1" });
    let item: Item = serde_json::from_value(with_id.clone()).expect("deserialize a trigger");
    assert_eq!(serde_json::to_value(&item).unwrap(), with_id);
}

#[test]
fn compaction_trigger_still_reads_as_the_input_item_variant() {
    let input: InputItem =
        serde_json::from_value(json!({ "type": "compaction_trigger" })).expect("deserialize");
    assert!(matches!(input, InputItem::CompactionTrigger(_)));

    // The `Item` form, wrapped as an input item, serializes to the same JSON.
    let wrapped = InputItem::Item(Item::CompactionTrigger(Default::default()));
    assert_eq!(
        serde_json::to_value(&wrapped).unwrap(),
        json!({ "type": "compaction_trigger" })
    );
}
