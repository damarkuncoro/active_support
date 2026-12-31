use active_support_rs::prelude::*;

#[test]
fn array_validation() {
    let v = [1, 2, 3, 4];
    let s = &v[..];
    assert_eq!(s.second(), Some(&2));
    assert_eq!(s.third(), Some(&3));
    assert_eq!(s.fourth(), Some(&4));
    assert_eq!(s.fifth(), None);
    assert_eq!(s.forty_two(), None);
    assert_eq!(s.from(1), &[2, 3, 4]);
    assert_eq!(s.to(2), &[1, 2, 3]);
    assert!(s.many());
    assert_eq!(s.sole(), None);
    let single = [42];
    assert_eq!(single.sole(), Some(&42));
    assert_eq!(active_support_rs::ArrayExt::without(s, &[2]), vec![1, 3, 4]);
    let blank_arr: Vec<String> = vec!["".to_string(), "x".to_string()];
    assert_eq!(blank_arr.compact_blank(), vec!["x".to_string()]);
    assert_eq!(
        active_support_rs::ArrayExt::split(s, &2),
        vec![vec![1], vec![3, 4]]
    );
    assert_eq!(s.in_groups(2), vec![vec![1, 2], vec![3, 4]]);
    let g = s.in_groups_of(2);
    assert_eq!(g.len(), 2);
    assert_eq!(s.to_sentence(), "1, 2, 3, and 4");
    let empty: [i32; 0] = [];
    assert!(!empty.many());
}
