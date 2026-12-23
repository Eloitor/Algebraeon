use algebraeon_sets::sets::*;
use algebraeon_structures::*;

#[test]
fn product_samples_require_both_factors() {
    let empty = EnumeratedFiniteSetStructure::new(0);
    let s = EnumeratedFiniteSetStructure::new(1);
    for p in [
        CartesianProductSetStructure::new(empty.clone(), s.clone()),
        CartesianProductSetStructure::new(s.clone(), empty),
    ] {
        assert!(p.generate_random_elements(0).next().is_none());
    }
    let p = CartesianProductSetStructure::new(s.clone(), s);
    assert_eq!(p.generate_random_elements(u64::MAX).next(), Some((0, 0)));
}
