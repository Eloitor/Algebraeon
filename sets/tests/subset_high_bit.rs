use algebraeon_sets::combinatorics::*;

#[test]
fn subset_high_bit() {
    let n = usize::BITS as usize;
    assert_eq!(all_subsets(n).size_hint().1, None);
    assert_eq!(all_subsets(n).nth(1usize << (n - 1)), Some(vec![n - 1]));
    let mut it = all_subsets(n + 1);
    assert_eq!(it.nth(usize::MAX), Some((0..n).collect()));
    assert_eq!(it.next(), Some(vec![n]));
    assert_eq!(it.nth(usize::MAX), None);
    assert_eq!(
        all_subsets(0).collect::<Vec<_>>(),
        vec![Vec::<usize>::new()]
    );
    assert_eq!(all_subsets(4).count(), 16);
}
