//! Integration tests that exercise `ConfigStore` through its public API,
//! exactly as an external crate would consume it.

use agent_config_store::ConfigStore;
use serde_json::json;

#[test]
fn typical_agent_config_workflow() {
    let mut cfg = ConfigStore::new();
    cfg.set("model", "claude-opus-4-7");
    cfg.set("max_turns", 12i64);
    cfg.set("temperature", 0.3f64);
    cfg.set("stream", true);

    assert_eq!(cfg.get_str("model"), Some("claude-opus-4-7"));
    assert_eq!(cfg.get_int("max_turns"), Some(12));
    assert!((cfg.get_float("temperature").unwrap() - 0.3).abs() < 1e-9);
    assert_eq!(cfg.get_bool("stream"), Some(true));

    // Unset keys fall back to provided defaults.
    assert_eq!(cfg.get_int_or("retries", 3), 3);
    assert_eq!(cfg.get_str_or("region", "us"), "us");
}

#[test]
fn base_overlay_merge_layers_config() {
    let mut base = ConfigStore::new();
    base.set("model", "claude-opus-4-7");
    base.set("max_turns", 5i64);

    let mut overlay = ConfigStore::new();
    overlay.set("max_turns", 20i64); // overrides base
    overlay.set("debug", true); // new key

    base.merge(&overlay);

    assert_eq!(base.get_int("max_turns"), Some(20));
    assert_eq!(base.get_str("model"), Some("claude-opus-4-7"));
    assert_eq!(base.get_bool("debug"), Some(true));
    assert_eq!(base.keys(), vec!["debug", "max_turns", "model"]);
}

#[test]
fn json_round_trip_preserves_nested_data() {
    let mut cfg = ConfigStore::new();
    cfg.set("tools", json!(["search", "code", "browser"]));
    cfg.set("limits", json!({ "rpm": 60, "tpm": 100_000 }));
    cfg.set("model", "claude-opus-4-7");

    let serialized = cfg.to_json();
    let restored = ConfigStore::from_json(&serialized);

    assert_eq!(restored.get_array("tools").unwrap().len(), 3);
    assert_eq!(
        restored.get_object("limits").unwrap().get("rpm").unwrap(),
        60
    );
    assert_eq!(restored.get_str("model"), Some("claude-opus-4-7"));
}

#[test]
fn from_iter_and_extend_build_and_layer() {
    let mut cfg =
        ConfigStore::from_iter([("model", json!("claude-opus-4-7")), ("max_turns", json!(8))]);
    assert_eq!(cfg.len(), 2);

    cfg.extend([("max_turns", json!(16)), ("debug", json!(true))]);
    assert_eq!(cfg.get_int("max_turns"), Some(16));
    assert_eq!(cfg.get_bool("debug"), Some(true));
    assert_eq!(cfg.len(), 3);
}

#[test]
fn get_or_insert_seeds_defaults_lazily() {
    let mut cfg = ConfigStore::new();
    cfg.set("model", "claude-opus-4-7");

    // Existing key is untouched.
    assert_eq!(
        cfg.get_or_insert("model", "fallback"),
        &json!("claude-opus-4-7")
    );
    // Missing key is seeded and returned.
    assert_eq!(cfg.get_or_insert_with("max_turns", || 10i64), &json!(10));
    assert!(cfg.contains("max_turns"));
}
