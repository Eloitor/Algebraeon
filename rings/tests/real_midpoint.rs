use algebraeon_rings::{
    isolated_algebraic::{RealAlgebraic, RealIsolatingRegion},
    structure::MetaPositiveRealNthRootSignature,
};
use algebraeon_structures::Rational;
#[test]
fn approximation_is_the_midpoint_after_each_refinement() {
    let mut x = RealAlgebraic::Rational(Rational::TWO).nth_root(2).unwrap();
    for _ in 0..4 {
        let RealIsolatingRegion::Interval(a, b) = x.isolate() else {
            panic!()
        };
        assert_eq!(x.approximate() * Rational::TWO, a + b);
        x.refine_mut();
    }
}
