use active_support::prelude::*;

#[test]
fn object_validation() {
    let v = [1, 2, 3];
    assert!(2.is_in(&v));
    assert!(!9.is_in(&v));
    assert_eq!(5_i32.presence_cloned(), Some(5));
    assert_eq!(0_i32.presence_cloned(), Some(0));
}
