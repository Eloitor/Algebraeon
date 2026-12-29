use algebraeon_rings::{isolated_algebraic::RealAlgebraic, structure::*};
use algebraeon_structures::Rational;
#[test]
fn scaled_square_root_has_full_precision() {
    let x = RealAlgebraic::Rational(Rational::TWO).nth_root(2).unwrap();
    let s = Rational::from_integers(1, 1u128 << 70);
    let y = x.mul(&RealAlgebraic::Rational(s));
    assert_eq!(y.as_f64() * 2f64.powi(70), std::f64::consts::SQRT_2);
    assert_eq!(y.as_f32() * 2f32.powi(70), std::f32::consts::SQRT_2);
}

#[test]
fn rational_just_above_a_single_precision_midpoint() {
    let n = (1u64 << 55) + (1u64 << 31) + 1;
    let x = Rational::from_integers(n, 1u64 << 55);
    assert_eq!(RealAlgebraic::Rational(x).as_f32(), 1.0f32.next_up());
}
