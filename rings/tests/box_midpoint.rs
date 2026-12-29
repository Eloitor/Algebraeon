use algebraeon_rings::isolated_algebraic::{ComplexAlgebraic, ComplexIsolatingRegion};
use algebraeon_structures::Rational;
#[test]
fn approximate_i_at_the_centre_of_its_box() {
    let mut z = ComplexAlgebraic::i();
    assert_eq!(z.approximate(), (Rational::ZERO, Rational::ONE));
    z.refine_mut();
    let ComplexIsolatingRegion::Box(a, b, c, d) = z.isolate() else {
        panic!()
    };
    let (re, im) = z.approximate();
    assert_eq!(re * Rational::TWO, a + b);
    assert_eq!(im * Rational::TWO, c + d);
}
