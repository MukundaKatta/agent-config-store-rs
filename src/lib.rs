/*!
agent-config-store: typed key-value config store for LLM agents.

```rust
use agent_config_store::ConfigStore;

let mut cfg = ConfigStore::new();
cfg.set("max_turns", 10i64);
cfg.set("model", "claude-opus-4-7");
assert_eq!(cfg.get_int("max_turns"), Some(10));
assert_eq!(cfg.get_str("model"), Some("claude-opus-4-7"));
```
*/

use serde_json::Value;
use std::collections::HashMap;

/// Type-erased config store backed by JSON values.
#[derive(Debug, Default, Clone)]
pub struct ConfigStore {
    data: HashMap<String, Value>,
}

impl ConfigStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Set a value (accepts any type that converts to JSON Value).
    pub fn set<V: Into<Value>>(&mut self, key: &str, value: V) {
        self.data.insert(key.to_string(), value.into());
    }

    /// Get the raw JSON value.
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.data.get(key)
    }

    /// Get as string slice.
    pub fn get_str(&self, key: &str) -> Option<&str> {
        self.data.get(key)?.as_str()
    }

    /// Get as i64.
    pub fn get_int(&self, key: &str) -> Option<i64> {
        self.data.get(key)?.as_i64()
    }

    /// Get as f64.
    pub fn get_float(&self, key: &str) -> Option<f64> {
        self.data.get(key)?.as_f64()
    }

    /// Get as bool.
    pub fn get_bool(&self, key: &str) -> Option<bool> {
        self.data.get(key)?.as_bool()
    }

    /// Get string with a default.
    pub fn get_str_or<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.get_str(key).unwrap_or(default)
    }

    /// Get int with a default.
    pub fn get_int_or(&self, key: &str, default: i64) -> i64 {
        self.get_int(key).unwrap_or(default)
    }

    /// Get float with a default.
    pub fn get_float_or(&self, key: &str, default: f64) -> f64 {
        self.get_float(key).unwrap_or(default)
    }

    /// Get bool with a default.
    pub fn get_bool_or(&self, key: &str, default: bool) -> bool {
        self.get_bool(key).unwrap_or(default)
    }

    /// True if key exists.
    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    /// Remove a key.
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.data.remove(key)
    }

    /// All keys (sorted).
    pub fn keys(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.data.keys().map(|s| s.as_str()).collect();
        v.sort();
        v
    }

    /// Number of entries.
    pub fn len(&self) -> usize { self.data.len() }
    pub fn is_empty(&self) -> bool { self.data.is_empty() }

    /// Merge another store; other wins on conflict.
    pub fn merge(&mut self, other: &ConfigStore) {
        for (k, v) in &other.data {
            self.data.insert(k.clone(), v.clone());
        }
    }

    /// Serialize to JSON object.
    pub fn to_json(&self) -> Value {
        Value::Object(self.data.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
    }

    /// Load from a JSON object; ignores non-object input.
    pub fn from_json(value: &Value) -> Self {
        let mut store = Self::new();
        if let Some(obj) = value.as_object() {
            for (k, v) in obj {
                store.data.insert(k.clone(), v.clone());
            }
        }
        store
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn set_and_get_str() {
        let mut c = ConfigStore::new();
        c.set("model", "claude-opus-4-7");
        assert_eq!(c.get_str("model"), Some("claude-opus-4-7"));
    }

    #[test]
    fn set_and_get_int() {
        let mut c = ConfigStore::new();
        c.set("turns", 5i64);
        assert_eq!(c.get_int("turns"), Some(5));
    }

    #[test]
    fn set_and_get_float() {
        let mut c = ConfigStore::new();
        c.set("temp", 0.7f64);
        let v = c.get_float("temp").unwrap();
        assert!((v - 0.7).abs() < 1e-9);
    }

    #[test]
    fn set_and_get_bool() {
        let mut c = ConfigStore::new();
        c.set("debug", true);
        assert_eq!(c.get_bool("debug"), Some(true));
    }

    #[test]
    fn missing_key_returns_none() {
        let c = ConfigStore::new();
        assert_eq!(c.get("nope"), None);
        assert_eq!(c.get_str("nope"), None);
        assert_eq!(c.get_int("nope"), None);
    }

    #[test]
    fn defaults_on_missing() {
        let c = ConfigStore::new();
        assert_eq!(c.get_str_or("k", "default"), "default");
        assert_eq!(c.get_int_or("k", 42), 42);
        assert_eq!(c.get_float_or("k", 1.0), 1.0);
        assert_eq!(c.get_bool_or("k", false), false);
    }

    #[test]
    fn contains_key() {
        let mut c = ConfigStore::new();
        c.set("x", 1i64);
        assert!(c.contains("x"));
        assert!(!c.contains("y"));
    }

    #[test]
    fn remove_key() {
        let mut c = ConfigStore::new();
        c.set("x", 1i64);
        assert!(c.remove("x").is_some());
        assert!(!c.contains("x"));
    }

    #[test]
    fn len_and_empty() {
        let mut c = ConfigStore::new();
        assert!(c.is_empty());
        c.set("a", 1i64);
        assert_eq!(c.len(), 1);
    }

    #[test]
    fn keys_sorted() {
        let mut c = ConfigStore::new();
        c.set("z", 1i64);
        c.set("a", 2i64);
        c.set("m", 3i64);
        let keys = c.keys();
        assert_eq!(keys, vec!["a", "m", "z"]);
    }

    #[test]
    fn merge_other_wins() {
        let mut a = ConfigStore::new();
        a.set("x", 1i64);
        let mut b = ConfigStore::new();
        b.set("x", 99i64);
        b.set("y", 2i64);
        a.merge(&b);
        assert_eq!(a.get_int("x"), Some(99));
        assert_eq!(a.get_int("y"), Some(2));
    }

    #[test]
    fn to_json_and_from_json_roundtrip() {
        let mut c = ConfigStore::new();
        c.set("model", "gpt-5.4");
        c.set("max_tokens", 1024i64);
        let j = c.to_json();
        let c2 = ConfigStore::from_json(&j);
        assert_eq!(c2.get_str("model"), Some("gpt-5.4"));
        assert_eq!(c2.get_int("max_tokens"), Some(1024));
    }

    #[test]
    fn from_json_non_object_is_empty() {
        let c = ConfigStore::from_json(&json!([1, 2, 3]));
        assert!(c.is_empty());
    }

    #[test]
    fn clone_is_independent() {
        let mut c = ConfigStore::new();
        c.set("x", 1i64);
        let mut c2 = c.clone();
        c2.set("x", 99i64);
        assert_eq!(c.get_int("x"), Some(1));
    }

    #[test]
    fn get_raw_value() {
        let mut c = ConfigStore::new();
        c.set("arr", json!([1, 2, 3]));
        let v = c.get("arr").unwrap();
        assert_eq!(v[1], 2);
    }
}
