#[test]
fn oversized_subset() {
    use algebraeon_sets::combinatorics::*;
    assert_eq!(subsets_colex(3, usize::MAX).next(), None);
    assert_eq!(subsets_lex(3, usize::MAX).next(), None);
    let mut it = LexicographicSubsetsWithRemovals::new(2, usize::MAX);
    it.exclude(0);
    assert_eq!(it.next(), None);
    assert_eq!(subsets_colex(0, 0).next(), Some(vec![]));
}
