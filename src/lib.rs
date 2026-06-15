/*!
agent-config-store: a typed key-value config store for LLM agents.

Values are stored as [`serde_json::Value`] under string keys and read back
through typed accessors ([`ConfigStore::get_str`], [`ConfigStore::get_int`], …)
with optional defaults. It is meant for the common agent-runtime need of holding
loosely-typed settings — model name, max turns, temperature, debug flags, and
arbitrary nested data — in one place, while reading them out with the concrete
type you expect at the call site.

```rust
use agent_config_store::ConfigStore;

let mut cfg = ConfigStore::new();
cfg.set("max_turns", 10i64);
cfg.set("model", "claude-opus-4-7");
assert_eq!(cfg.get_int("max_turns"), Some(10));
assert_eq!(cfg.get_str("model"), Some("claude-opus-4-7"));

// Defaulting accessors return your fallback when a key is missing
// or stored with a different type.
assert_eq!(cfg.get_int_or("retries", 3), 3);
assert_eq!(cfg.get_str_or("model", "fallback"), "claude-opus-4-7");
```

Build a store directly from pairs, or merge/round-trip via JSON:

```rust
use agent_config_store::ConfigStore;

let cfg = ConfigStore::from_iter([
    ("model", serde_json::json!("claude-opus-4-7")),
    ("max_turns", serde_json::json!(5)),
]);
let restored = ConfigStore::from_json(&cfg.to_json());
assert_eq!(restored.get_int("max_turns"), Some(5));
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

    /// Get as a JSON array slice.
    ///
    /// Returns `None` if the key is absent or the stored value is not an array.
    pub fn get_array(&self, key: &str) -> Option<&Vec<Value>> {
        self.data.get(key)?.as_array()
    }

    /// Get as a JSON object map.
    ///
    /// Returns `None` if the key is absent or the stored value is not an object.
    pub fn get_object(&self, key: &str) -> Option<&serde_json::Map<String, Value>> {
        self.data.get(key)?.as_object()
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

    /// Get the raw value for `key`, inserting `default` first if the key is absent.
    ///
    /// Returns a reference to the value now stored under `key`. Use this to read
    /// a setting while guaranteeing it has a concrete value afterwards.
    pub fn get_or_insert<V: Into<Value>>(&mut self, key: &str, default: V) -> &Value {
        self.data
            .entry(key.to_string())
            .or_insert_with(|| default.into())
    }

    /// Like [`get_or_insert`](Self::get_or_insert) but the default is only
    /// computed when the key is missing.
    pub fn get_or_insert_with<V, F>(&mut self, key: &str, default: F) -> &Value
    where
        V: Into<Value>,
        F: FnOnce() -> V,
    {
        self.data
            .entry(key.to_string())
            .or_insert_with(|| default().into())
    }

    /// True if key exists.
    pub fn contains(&self, key: &str) -> bool {
        self.data.contains_key(key)
    }

    /// Remove a key, returning the value it held (if any).
    pub fn remove(&mut self, key: &str) -> Option<Value> {
        self.data.remove(key)
    }

    /// Remove all entries, leaving the store empty.
    pub fn clear(&mut self) {
        self.data.clear();
    }

    /// All keys (sorted).
    pub fn keys(&self) -> Vec<&str> {
        let mut v: Vec<&str> = self.data.keys().map(|s| s.as_str()).collect();
        v.sort();
        v
    }

    /// Iterate over `(key, value)` pairs in arbitrary order.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &Value)> {
        self.data.iter().map(|(k, v)| (k.as_str(), v))
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// True if the store holds no entries.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// Merge another store; other wins on conflict.
    pub fn merge(&mut self, other: &ConfigStore) {
        for (k, v) in &other.data {
            self.data.insert(k.clone(), v.clone());
        }
    }

    /// Serialize to JSON object.
    pub fn to_json(&self) -> Value {
        Value::Object(
            self.data
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect(),
        )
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

impl<K, V> Extend<(K, V)> for ConfigStore
where
    K: Into<String>,
    V: Into<Value>,
{
    /// Insert each `(key, value)` pair, overwriting existing keys.
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) {
        for (k, v) in iter {
            self.data.insert(k.into(), v.into());
        }
    }
}

impl<K, V> FromIterator<(K, V)> for ConfigStore
where
    K: Into<String>,
    V: Into<Value>,
{
    /// Build a store from an iterator of `(key, value)` pairs.
    fn from_iter<I: IntoIterator<Item = (K, V)>>(iter: I) -> Self {
        let mut store = Self::new();
        store.extend(iter);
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
        assert!(!c.get_bool_or("k", false));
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

    #[test]
    fn get_array_and_object() {
        let mut c = ConfigStore::new();
        c.set("tools", json!(["search", "code"]));
        c.set("limits", json!({"rpm": 60}));
        c.set("model", "claude");

        let arr = c.get_array("tools").unwrap();
        assert_eq!(arr.len(), 2);
        assert_eq!(arr[0], "search");

        let obj = c.get_object("limits").unwrap();
        assert_eq!(obj.get("rpm").unwrap(), 60);

        // Wrong type / missing key yields None rather than panicking.
        assert_eq!(c.get_array("model"), None);
        assert_eq!(c.get_object("model"), None);
        assert_eq!(c.get_array("absent"), None);
    }

    #[test]
    fn get_or_insert_inserts_when_absent() {
        let mut c = ConfigStore::new();
        assert_eq!(c.get_or_insert("max_turns", 8i64), &json!(8));
        // Already present: existing value is kept, default ignored.
        c.set("model", "claude");
        assert_eq!(c.get_or_insert("model", "other"), &json!("claude"));
        assert_eq!(c.get_str("model"), Some("claude"));
        assert!(c.contains("max_turns"));
    }

    #[test]
    fn get_or_insert_with_only_calls_on_miss() {
        let mut c = ConfigStore::new();
        c.set("present", 1i64);

        let mut calls = 0;
        c.get_or_insert_with("present", || {
            calls += 1;
            99i64
        });
        assert_eq!(calls, 0, "closure must not run when key exists");

        c.get_or_insert_with("missing", || {
            calls += 1;
            42i64
        });
        assert_eq!(calls, 1);
        assert_eq!(c.get_int("missing"), Some(42));
    }

    #[test]
    fn clear_empties_store() {
        let mut c = ConfigStore::new();
        c.set("a", 1i64);
        c.set("b", 2i64);
        assert_eq!(c.len(), 2);
        c.clear();
        assert!(c.is_empty());
        assert_eq!(c.get_int("a"), None);
    }

    #[test]
    fn iter_visits_all_pairs() {
        let mut c = ConfigStore::new();
        c.set("a", 1i64);
        c.set("b", 2i64);
        let mut pairs: Vec<(&str, i64)> = c.iter().map(|(k, v)| (k, v.as_i64().unwrap())).collect();
        pairs.sort();
        assert_eq!(pairs, vec![("a", 1), ("b", 2)]);
    }

    #[test]
    fn from_iter_builds_store() {
        let c = ConfigStore::from_iter([("model", json!("claude")), ("max_turns", json!(5))]);
        assert_eq!(c.len(), 2);
        assert_eq!(c.get_str("model"), Some("claude"));
        assert_eq!(c.get_int("max_turns"), Some(5));
    }

    #[test]
    fn extend_overwrites_existing_keys() {
        let mut c = ConfigStore::new();
        c.set("x", 1i64);
        c.extend([("x", json!(99)), ("y", json!(2))]);
        assert_eq!(c.get_int("x"), Some(99));
        assert_eq!(c.get_int("y"), Some(2));
    }
}
