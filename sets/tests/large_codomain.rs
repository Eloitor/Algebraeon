#[test]
fn large_codomain() {
    use algebraeon_sets::sets::*;
    use algebraeon_structures::*;
    let one = ConstSizeEnumeratedFiniteSetStructure::<1>::new();
    let range = EnumeratedFiniteSetStructure::new(usize::MAX);
    let mut maps = one.functions_to(&range).generate_all_elements();
    assert_eq!(maps.next(), Some(vec![0]));
    assert_eq!(maps.next(), Some(vec![1]));
    let mut arrays = one.const_size_functions_to(&range).generate_all_elements();
    assert_eq!(arrays.next().unwrap()[0], 0);
    assert_eq!(arrays.next().unwrap()[0], 1);
    let empty = EnumeratedFiniteSetStructure::new(0);
    assert_eq!(
        range.functions_to(&empty).generate_all_elements().next(),
        None
    );
    assert_eq!(
        empty
            .functions_to(&empty)
            .generate_all_elements()
            .collect::<Vec<_>>(),
        vec![Vec::<usize>::new()]
    );
    let two = EnumeratedFiniteSetStructure::new(2);
    assert_eq!(
        two.functions_to(&two).list_all_elements(),
        vec![vec![0, 0], vec![0, 1], vec![1, 0], vec![1, 1]]
    );
}
