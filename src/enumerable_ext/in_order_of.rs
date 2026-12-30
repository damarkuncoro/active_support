use std::collections::HashMap;
use std::hash::Hash;

/// Reorder elements to match the order of keys in `series`.
///
/// When `filter` is `true`, elements whose key is not in `series` are dropped.
/// When `filter` is `false`, unmatched elements are appended after matched ones
/// preserving their relative order.
///
/// Mirrors `Enumerable#in_order_of` from ActiveSupport.
pub fn in_order_of<T, K, F>(slice: &[T], key_fn: F, series: &[K], filter: bool) -> Vec<T>
where
    T: Clone,
    K: Eq + Hash,
    F: Fn(&T) -> K,
{
    if filter {
        let mut grouped: HashMap<K, Vec<T>> = HashMap::new();
        for item in slice {
            grouped.entry(key_fn(item)).or_default().push(item.clone());
        }
        let mut out = Vec::new();
        for key in series {
            if let Some(items) = grouped.remove(key) {
                out.extend(items);
            }
        }
        out
    } else {
        let rank: HashMap<&K, usize> = series.iter().enumerate().map(|(i, k)| (k, i)).collect();
        let fallback = series.len();
        let mut indexed: Vec<(usize, usize, T)> = slice
            .iter()
            .enumerate()
            .map(|(orig_idx, item)| {
                let k = key_fn(item);
                let r = rank.get(&k).copied().unwrap_or(fallback);
                (r, orig_idx, item.clone())
            })
            .collect();
        indexed.sort_by_key(|(r, orig_idx, _)| (*r, *orig_idx));
        indexed.into_iter().map(|(_, _, item)| item).collect()
    }
}
