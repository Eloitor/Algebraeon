use algebraeon_rings::{
    approximation::{RealApproximatePoint, e},
    structure::*,
};
use algebraeon_structures::Rational;
#[test]
fn the_sign_is_known_only_after_refinement() {
    let small = || {
        let c = RealApproximatePoint::from_rat(Rational::from_integers(5, 2));
        let tiny = RealApproximatePoint::from_rat(
            Rational::try_from(f64::from_bits(1)).unwrap() / Rational::TWO,
        );
        e().sub(&c).mul(&tiny)
    };
    assert_eq!(small().as_f64().to_bits(), 0);
    assert_eq!(small().as_f32().to_bits(), 0);
    assert_eq!(small().neg().as_f64().to_bits(), (-0.0f64).to_bits());
}
