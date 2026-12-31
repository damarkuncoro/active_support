use active_support_rs::prelude::*;
use active_support_rs::range_ext::SoleItemExpectedError;

#[test]
#[allow(clippy::reversed_empty_ranges)]
fn range_validation() {
    assert!((1..5).overlaps(&(4..6)));
    assert!((1..5).overlap(&(4..6)));
    assert!(!(1..5).overlaps(&(5..9)));
    assert!(!(3..3).overlaps(&(1..5)));

    assert!((1..=5).overlaps(&(5..=9)));
    assert!(!(1..=5).overlaps(&(6..=9)));
    assert!((1..=5).covers_range(&(2..=4)));
    assert!(!(1..=5).covers_range(&(2..=6)));
    assert!((1..5).covers_range(&(1..5)));
    assert!(!(1..5).covers_range(&(0..5)));

    assert_eq!((1..=1).sole_item(), Ok(1));
    assert_eq!(
        (2..1).sole_item(),
        Err(SoleItemExpectedError("no item found".to_string()))
    );
    assert_eq!(
        (1..=3).sole_item(),
        Err(SoleItemExpectedError("multiple items found".to_string()))
    );

    assert_eq!((1..=100).to_fs("db"), "BETWEEN '1' AND '100'");
    assert_eq!((1..100).to_fs("db"), "BETWEEN '1' AND '100'");
    assert_eq!((1..=100).to_fs("default"), "1..=100");
}
