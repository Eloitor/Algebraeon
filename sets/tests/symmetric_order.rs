#[test]
fn symmetric_order() {
    use algebraeon_sets::sets::*;
    use algebraeon_structures::*;
    let expected = Natural::from(51_090_942_171_709_440_000u128);
    let s = ConstSizeEnumeratedFiniteSetStructure::<21>::new();
    assert_eq!(s.permutations().size(), expected);
    assert_eq!(s.const_size_permutations().size(), expected);
    assert_eq!(
        EnumeratedFiniteSetStructure::new(0).permutations().size(),
        Natural::ONE
    );
}
