use algebraeon_rings::structure::*;
use algebraeon_structures::*;

use algebraeon_rings::approximation::{RealApproximatePoint, Subset, e};
#[test]
fn product_extrema_depend_on_both_signs() {
    let x = e();
    for (a, b, lo, hi) in [
        (x.clone(), x.clone(), 4, 9),
        (x.clone(), x.neg(), -9, -4),
        (x.neg(), x.clone(), -9, -4),
        (x.neg(), x.neg(), 4, 9),
    ] {
        let y = RealApproximatePoint::mul(&a, &b);
        let Subset::Interval(i) = y.lock().rational_interval_neighbourhood() else {
            panic!()
        };
        assert_eq!(i.a(), &Rational::from(lo));
        assert_eq!(i.b(), &Rational::from(hi));
    }
}
