use algebraeon_rings::{algebraic_number_field::*, structure::*};
use algebraeon_structures::*;

#[test]
fn quadratic_bases_match_the_field_discriminant() {
    for d in [-3, -2, -1, 2, 3, 5] {
        let k = QuadraticNumberFieldStructure::new(d.into()).unwrap();
        let ring = k.roi();
        for basis in [k.integral_basis(), ring.integral_basis()] {
            assert_eq!(basis.len(), 2);
            assert!(k.equal(&basis[0], &k.one()));
            assert!(ring.is_element(&basis[1]));
            // The discriminant of (1, a + b sqrt(d)) is 4 d b².
            let b = &basis[1].algebraic_part;
            assert_eq!(
                Rational::from(4 * d) * b * b,
                Rational::from(k.discriminant())
            );
        }
    }
}
