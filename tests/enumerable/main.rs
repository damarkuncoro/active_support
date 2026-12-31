use active_support_rs::prelude::*;

#[test]
fn enumerable_validation() {
    let v = [1, 2, 2, 3];
    let s = &v[..];
    assert_eq!(s.sum(), 8);
    let idx = s.index_by(|x| *x);
    assert_eq!(idx.len(), 3);
    let g = s.group_by(|x| *x % 2);
    assert_eq!(g.get(&0).unwrap().len(), 2);
    let pl = s.pluck(|x| *x * 2);
    assert_eq!(pl, vec![2, 4, 4, 6]);
    assert!(!s.exclude(&1));
    assert!(s.exclude(&9));
    let t = s.tally();
    assert_eq!(t.get(&2), Some(&2));
    assert_eq!(s.minimum(), Some(&1));
    assert_eq!(s.maximum(), Some(&3));
}
