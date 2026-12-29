#[test]
fn sparse_cuts() {
    use algebraeon_sets::combinatorics::*;
    let mut it = compositions_sized(usize::MAX, 2);
    assert_eq!(it.next(), Some(vec![1, usize::MAX - 1]));
    assert_eq!(it.next(), Some(vec![2, usize::MAX - 2]));
    for n in 0..=8 {
        for k in 0..=n + 1 {
            assert!(subsets_lex(n, k).eq(LexicographicSubsetsWithRemovals::new(n, k)));
        }
    }
}
