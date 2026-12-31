use active_support_rs::hash_ext::HashOptionExt;
use active_support_rs::prelude::*;
use serde_json::json;
use std::collections::HashMap;

#[test]
fn hash_validation() {
    let mut h: HashMap<String, i32> = HashMap::new();
    h.insert("a".into(), 1);
    h.insert("b".into(), 2);
    let rev = h.reverse_merge(&{
        let mut m = HashMap::new();
        m.insert("a".into(), 9);
        m.insert("c".into(), 3);
        m
    });
    assert_eq!(rev.get("a"), Some(&1));
    assert_eq!(rev.get("c"), Some(&3));
    let sl = h.slice(&["a".to_string()]);
    assert_eq!(sl.len(), 1);
    assert_eq!(sl.get("a"), Some(&1));
    let ex = h.except(&["a".to_string()]);
    assert_eq!(ex.len(), 1);
    assert!(!ex.contains_key("a"));
    assert!(
        h.assert_valid_keys(&["a".to_string(), "b".to_string()])
            .is_ok()
    );
    assert!(h.assert_valid_keys(&["a".to_string()]).is_err());
    let strk = h.stringify_keys();
    assert_eq!(strk.get("a"), Some(&1));
    let merged = h.merge(&{
        let mut m = HashMap::new();
        m.insert("a".into(), 9);
        m
    });
    assert_eq!(merged.get("a"), Some(&9));
    let mut oh: HashMap<String, Option<i32>> = HashMap::new();
    oh.insert("a".into(), Some(1));
    oh.insert("b".into(), None);
    assert_eq!(oh.compact().len(), 1);
    let a = json!({"a": {"b": 1}, "c": 2});
    let b = json!({"a": {"d": 3}, "c": 4});
    let m = active_support_rs::hash_ext::deep_merge(&a, &b);
    assert_eq!(m["a"]["b"], 1);
    assert_eq!(m["a"]["d"], 3);
    assert_eq!(m["c"], 4);
    let t = active_support_rs::hash_ext::deep_transform_keys(&json!({"a_b": 1}), &|k| {
        k.replace('_', "-")
    });
    assert_eq!(t["a-b"], 1);
    let v = active_support_rs::hash_ext::deep_transform_values(&json!({"a": 2}), &|x| {
        if let Some(n) = x.as_i64() {
            json!(n * 2)
        } else {
            x.clone()
        }
    });
    assert_eq!(v["a"], 4);
}
