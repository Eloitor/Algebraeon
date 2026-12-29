use algebraeon_rings::polynomial::Polynomial;
use algebraeon_structures::Rational;

#[test]
fn constant_splitting_field_is_rational() {
    let (field, roots) = Polynomial::constant(Rational::TWO).splitting_field();
    assert_eq!(field.degree(), 1);
    assert!(roots.is_empty());
}
