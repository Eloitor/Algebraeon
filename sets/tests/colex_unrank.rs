#[test]
fn colex_unrank() {
    use algebraeon_sets::sets::*;
    use algebraeon_structures::*;
    let s = EnumeratedFiniteSetStructure::new(usize::MAX);
    let pairs = s.fixed_size_finite_subsets(2);
    let pair = pairs
        .enumeration_to_element(&Natural::from(4usize))
        .unwrap();
    assert_eq!(pair.elems, vec![1, 3]);
    let last = pairs.size() - Natural::ONE;
    assert_eq!(
        pairs.enumeration_to_element(&last).unwrap().elems,
        vec![usize::MAX - 2, usize::MAX - 1]
    );
    for n in 0..=7 {
        let base = EnumeratedFiniteSetStructure::new(n);
        for k in 0..=n + 1 {
            let subsets = base.fixed_size_finite_subsets(k);
            for (i, subset) in subsets.list_all_elements().into_iter().enumerate() {
                assert_eq!(subsets.enumeration_to_element(&i.into()), Some(subset));
            }
            assert!(subsets.enumeration_to_element(&subsets.size()).is_none());
        }
    }
}
