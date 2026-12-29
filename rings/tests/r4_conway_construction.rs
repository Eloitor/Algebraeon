use algebraeon_rings::finite_fields::conway_finite_fields::ConwayFiniteFieldInclusion;

#[test]
fn unavailable_conway_inclusions_return_errors() {
    assert!(ConwayFiniteFieldInclusion::new(2, 1, 1_000_000).is_err());
    assert!(ConwayFiniteFieldInclusion::new(2, 0, 0).is_err());
    assert!(ConwayFiniteFieldInclusion::new(2, 2, 4).is_ok());
}
