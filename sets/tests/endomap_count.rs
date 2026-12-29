#[test]
fn endomap_count() {
    use algebraeon_sets::sets::*;
    use algebraeon_structures::*;
    let maps = |n| FiniteSetEndofunctions::new(EnumeratedFiniteSetStructure::new(n));
    assert_eq!(maps(16).size(), Natural::ONE << 64usize);
    for n in 0..=4 {
        assert_eq!(
            maps(n).size(),
            Natural::from(maps(n).generate_all_elements().count())
        );
    }
}
