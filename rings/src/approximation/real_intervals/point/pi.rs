/*
source: https://math.stackexchange.com/questions/2761351/arbitrarily-accurate-rational-approximations-of-pi-with-explicit-error-bound

    \pi = sum_{k=0}^{\infty} r(k)/16^k
    where r(k) = 4/(8k+1) - 2/(8k+4) - 1/(8k+5) - 1/(8k+6)

    Each r(k) is a sum of positive decreasing differences
    1/(8k+1) - 1/(8k+j) for j = 4, 4, 5, 6.
    Bounding all omitted r(k) by r(n+1) gives a geometric tail
    strictly smaller than r(n+1) / (15 * 16^n).
*/

use crate::{
    approximation::{
        rational_interval::RationalInterval,
        real_intervals::{RealApproximatePointInterface, Subset},
    },
    structure::MetaMultiplicativeMonoidSignature,
};
use algebraeon_structures::*;

fn r(k: Natural) -> Rational {
    let k8 = Integer::from(8) * Integer::from(k);
    Rational::from_integers(Integer::from(4), &k8 + Integer::from(1))
        - Rational::from_integers(Integer::from(2), &k8 + Integer::from(4))
        - Rational::from_integers(Integer::from(1), &k8 + Integer::from(5))
        - Rational::from_integers(Integer::from(1), k8 + Integer::from(6))
}

#[derive(Debug, Clone)]
pub struct Pi {
    n: usize,
    t: Rational, // sum_{k=0}^n r(k)/16^k
}

impl Pi {
    pub fn new() -> Self {
        Self {
            n: 0,
            t: r(Natural::ZERO),
        }
    }

    fn tail_bound(&self) -> Rational {
        let n = Natural::from(self.n);
        r(&n + Natural::ONE) / (Rational::from(15) * Rational::from(16).nat_pow(&n))
    }
}

impl RealApproximatePointInterface for Pi {
    fn rational_interval_neighbourhood(&self) -> Subset {
        Subset::Interval(RationalInterval::new_unchecked(
            self.t.clone(),
            &self.t + self.tail_bound(),
        ))
    }

    fn length(&self) -> Rational {
        self.tail_bound()
    }

    fn refine(&mut self) {
        self.n += 1;
        let k = Natural::from(self.n);
        let d = Rational::from(16).nat_pow(&k);
        self.t += r(k) / d;
    }
}
