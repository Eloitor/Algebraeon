#[test]
fn permutation_prefix() {
    use algebraeon_sets::sets::*;
    use algebraeon_structures::*;
    let s = ConstSizeEnumeratedFiniteSetStructure::<21>::new();
    let arrays = s.const_size_permutations();
    let sparse = s.permutations();
    let mut a = arrays.clone().generate_all_elements();
    let mut b = sparse.clone().generate_all_elements();
    assert_eq!(a.next(), Some(arrays.identity()));
    assert_eq!(b.next(), Some(sparse.identity()));
    assert_eq!(arrays.support_size(&a.next().unwrap()), 2);
    assert_eq!(sparse.support_size(&b.next().unwrap()), 2);
}
