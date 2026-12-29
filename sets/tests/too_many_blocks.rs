#[test]
fn too_many_blocks() {
    use algebraeon_sets::combinatorics::set_compositions_eq;
    assert_eq!(set_compositions_eq(2, usize::MAX).next(), None);
    assert_eq!(set_compositions_eq(0, 0).next(), Some(vec![]));
    assert_eq!(set_compositions_eq(3, 2).count(), 6);
}
