use std::collections::HashMap;
use std::path::{Path, PathBuf};

use active_support_rs::prelude::*;
use active_support_rs::security_utils::{fixed_length_secure_compare, secure_compare};
use active_support_rs::{HashWithIndifferentAccess, OrderedOptions};

#[test]
fn utilities_validation() {
    // StringInquirer & StrExt additions
    let env = "production".inquiry();
    assert!(env.is("production"));
    assert!(!env.is("development"));
    assert_eq!(env, "production");
    assert!(!env.is_blank());

    assert!("hello".exclude("ol"));
    assert!(!"hello".exclude("lo"));
    assert_eq!(
        "hello world".truncate_bytes(8, "..."),
        Ok("hello...".to_string())
    );
    assert_eq!("ééé".truncate_bytes(5, "…"), Ok("é…".to_string()));
    assert!("ééé".truncate_bytes(2, "...").is_err());

    // ArrayInquirer & ArrayExt additions
    let items = ["phone", "tablet"];
    let ai = items.inquiry();
    assert!(ai.any());
    assert!(ai.is("phone"));
    assert!(!ai.is("desktop"));
    assert!(ai.any_of(&["desktop", "tablet"]));
    assert!(!ai.any_of(&["watch", "tv"]));

    let nums = [1, 2, 3, 4];
    assert_eq!(nums.second_to_last(), Some(&3));
    assert_eq!(nums.third_to_last(), Some(&2));
    assert_eq!(nums.including(&[5, 6]), vec![1, 2, 3, 4, 5, 6]);
    assert_eq!(nums.excluding(&[2, 4]), vec![1, 3]);
    assert_eq!(
        active_support_rs::array_ext::wrap(None::<i32>),
        Vec::<i32>::new()
    );
    assert_eq!(active_support_rs::array_ext::wrap(Some(7)), vec![7]);
    let mut mixed = vec![1, 2, 3, 4, 5];
    let odds = active_support_rs::array_ext::extract(&mut mixed, |x| x % 2 == 1);
    assert_eq!(odds, vec![1, 3, 5]);
    assert_eq!(mixed, vec![2, 4]);

    // HashExt & EnumerableExt additions
    let mut h: HashMap<String, String> = HashMap::new();
    h.insert("a".into(), "ok".into());
    h.insert("b".into(), "   ".into());
    assert_eq!(h.compact_blank().len(), 1);
    let mut defaults: HashMap<String, String> = HashMap::new();
    defaults.insert("a".into(), "default".into());
    defaults.insert("c".into(), "added".into());
    let wd = h.with_defaults(&defaults);
    assert_eq!(wd.get("a").map(String::as_str), Some("ok"));
    assert_eq!(wd.get("c").map(String::as_str), Some("added"));
    let tk = h.transform_keys(|k| k.to_uppercase());
    assert!(tk.contains_key("A"));
    let tv = h.transform_values(|v| v.len());
    assert_eq!(tv.get("a"), Some(&2));

    let a = serde_json::json!({"a": 100, "c": {"x": 1}});
    let b = serde_json::json!({"a": 250, "c": {"x": 2, "y": 3}});
    let dm = active_support_rs::hash_ext::deep_merge_with(&a, &b, &|_k, va, vb| {
        serde_json::json!(va.as_i64().unwrap() + vb.as_i64().unwrap())
    });
    assert_eq!(dm["a"], 350);
    assert_eq!(dm["c"]["x"], 3);
    assert_eq!(dm["c"]["y"], 3);

    let s = [1, 2, 3, 4];
    assert_eq!(s.index_with(|x| x * x).get(&3), Some(&9));
    assert_eq!(s.pick(|x| x * 10), Some(10));
    assert!(s.many_with(|x| x % 2 == 0));
    assert!(!s.many_with(|x| *x == 2));
    assert_eq!(s.in_order_of(|x| *x, &[3, 1], true), vec![3, 1]);
    assert_eq!(s.in_order_of(|x| *x, &[3, 1], false), vec![3, 1, 2, 4]);

    // IntegerExt
    assert!(0.is_multiple_of(0));
    assert!(!6.is_multiple_of(5));
    assert!(10.is_multiple_of(2));
    assert_eq!(1.ordinal(), "st");
    assert_eq!(2.ordinal(), "nd");
    assert_eq!(3.ordinal(), "rd");
    assert_eq!(11.ordinal(), "th");
    assert_eq!((-1001).ordinalize(), "-1001st");
    assert_eq!(1002.ordinalize(), "1002nd");

    // SecurityUtils
    assert_eq!(fixed_length_secure_compare("secret", "secret"), Ok(true));
    assert_eq!(fixed_length_secure_compare("secret", "secr3t"), Ok(false));
    assert!(fixed_length_secure_compare("a", "ab").is_err());
    assert!(secure_compare("token", "token"));
    assert!(!secure_compare("token", "tok"));

    // Path blank & existence
    assert!(Path::new("").is_blank());
    assert!(!Path::new(" ").is_blank());
    assert!(PathBuf::from("").is_blank());
    assert!(Path::new("Cargo.toml").existence().is_some());
    assert!(
        Path::new("__nonexistent_file_12345__")
            .existence()
            .is_none()
    );

    // HashWithIndifferentAccess
    let mut hwia = HashWithIndifferentAccess::new();
    hwia.insert("name", "Alice");
    hwia.insert(String::from("role"), "admin");
    assert_eq!(hwia.get("name"), Some(&"Alice"));
    assert_eq!(hwia.get(String::from("role")), Some(&"admin"));
    assert_eq!(hwia.slice(&["name"]).len(), 1);
    assert_eq!(hwia.except(&["name"]).len(), 1);

    // OrderedOptions
    let mut opts = OrderedOptions::new();
    opts.set("host", "localhost");
    opts.set("port", "8080");
    opts.set("host", "127.0.0.1");
    assert_eq!(opts.keys(), &["host".to_string(), "port".to_string()]);
    assert_eq!(opts.get("host"), Some(&"127.0.0.1"));
    assert_eq!(opts.len(), 2);
}
