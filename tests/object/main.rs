use active_support_rs::prelude::*;

#[test]
fn object_validation() {
    let v = [1, 2, 3];
    assert!(2.is_in(&v));
    assert!(!9.is_in(&v));
    assert_eq!(5_i32.presence_cloned(), Some(5));
    assert_eq!(0_i32.presence_cloned(), Some(0));

    let values = [1, 2, 3];
    assert_eq!(2.presence_in(&values), Some(2));
    assert_eq!(9.presence_in(&values), None);
}
