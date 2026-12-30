use active_support::prelude::*;

#[test]
fn blank_validation() {
    assert!("".is_blank());
    assert!("   ".is_blank());
    assert!(!"x".is_blank());
    assert!("x".is_present());
    assert!("   ".is_present() == false);
    assert_eq!("".presence(), None);
    assert!("".presence().is_none());
    assert!("ok".presence().is_some());
    assert!(!().is_present());
    assert!(().is_blank());
    assert!(false.is_blank());
    assert!(!false.is_present());
    assert!(!true.is_blank());
    assert!(true.is_present());
}
