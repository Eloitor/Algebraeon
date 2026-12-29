#[test]
fn empty_codomain() {
    use algebraeon_sets::sets::*;
    use algebraeon_structures::*;
    let domain = EnumeratedFiniteSetStructure::new(usize::MAX);
    let empty = EnumeratedFiniteSetStructure::new(0);
    assert!(
        domain
            .functions_to(&empty)
            .list_all_elements_ordered()
            .is_empty()
    );
    assert_eq!(
        empty.functions_to(&empty).list_all_elements_ordered(),
        vec![Vec::<usize>::new()]
    );
}
