use algebraeon_rings::structure::*;
use algebraeon_structures::*;

use algebraeon_rings::{
    approximation::{RealApproximatePoint, Subset},
    continued_fraction::SimpleContinuedFraction,
};
#[derive(Clone, Debug)]
struct Finite(Vec<i32>);
impl SimpleContinuedFraction for Finite {
    fn coeff(&self, n: usize) -> Option<std::borrow::Cow<'_, Integer>> {
        self.0
            .get(n)
            .map(|&x| std::borrow::Cow::Owned(Integer::from(x)))
    }
}
#[test]
fn final_convergent_is_exact() {
    for (terms, num, den) in [(vec![0, 2], 1, 2), (vec![7], 7, 1), (vec![1, 2, 3], 10, 7)] {
        let x = RealApproximatePoint::from_continued_fraction(Finite(terms));
        let expected = Rational::from(num) / Rational::from(den);
        assert_eq!(x.as_f64(), f64::from(&expected));
        x.lock().refine();
        let Subset::Singleton(r) = x.lock().rational_interval_neighbourhood() else {
            panic!()
        };
        assert_eq!(r, expected);
    }
}
