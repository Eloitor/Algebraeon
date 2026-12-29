#[test]
fn colex_order() {
    use algebraeon_sets::sets::*;
    use algebraeon_structures::*;
    let s = OptionalStructure::new(EnumeratedFiniteSetStructure::new(3));
    for k in 0..=5 {
        let subsets = s.fixed_size_finite_subsets(k);
        let list = subsets.list_all_elements_ordered();
        assert_eq!(Natural::from(list.len()), subsets.size());
        for (i, subset) in list.iter().enumerate() {
            assert!(subsets.is_element(subset));
            assert_eq!(subsets.element_to_enumeration(subset), Natural::from(i));
        }
    }
    let large = EnumeratedFiniteSetStructure::new(usize::MAX);
    let list = large
        .fixed_size_finite_subsets(0)
        .list_all_elements_ordered();
    assert_eq!(list.len(), 1);
    assert!(list[0].elems.is_empty());
    assert!(
        s.fixed_size_finite_subsets(usize::MAX)
            .list_all_elements_ordered()
            .is_empty()
    );
}
