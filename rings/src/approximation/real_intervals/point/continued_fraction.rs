use crate::{
    approximation::{
        rational_interval::RationalInterval,
        real_intervals::{RealApproximatePointInterface, Subset},
    },
    continued_fraction::SimpleContinuedFraction,
};
use algebraeon_structures::*;
use std::fmt::Debug;

#[derive(Debug, Clone)]
pub struct SimpleContinuedFractionPoint<SCF: SimpleContinuedFraction> {
    scf: SCF,
    n: usize,
    previous: (Integer, Integer),
    current: (Integer, Integer),
}

impl<SCF: SimpleContinuedFraction> From<SCF> for SimpleContinuedFractionPoint<SCF> {
    fn from(scf: SCF) -> Self {
        let first = scf.coeff(0).unwrap().into_owned();
        let mut point = Self {
            scf,
            n: 0,
            previous: (Integer::ONE, Integer::ZERO),
            current: (first, Integer::ONE),
        };
        point.refine();
        point
    }
}

impl<SCF: SimpleContinuedFraction> SimpleContinuedFractionPoint<SCF> {
    fn bounds(&self) -> (Rational, Rational) {
        let current = Rational::from_integers(&self.current.0, &self.current.1);
        // The last convergent is the exact value, which an open interval
        // ending at that convergent would exclude.
        if self.scf.coeff(self.n + 1).is_none() {
            return (current.clone(), current);
        }
        let previous = Rational::from_integers(&self.previous.0, &self.previous.1);
        if self.n.is_multiple_of(2) {
            (current, previous)
        } else {
            (previous, current)
        }
    }

    pub fn a(&self) -> Rational {
        self.bounds().0
    }

    pub fn b(&self) -> Rational {
        self.bounds().1
    }

    pub fn refine(&mut self) {
        if let Some(a) = self.scf.coeff(self.n + 1) {
            let next = (
                a.as_ref() * &self.current.0 + &self.previous.0,
                a.as_ref() * &self.current.1 + &self.previous.1,
            );
            self.previous = std::mem::replace(&mut self.current, next);
            self.n += 1;
        }
    }
}

impl<SCF: SimpleContinuedFraction> RealApproximatePointInterface
    for SimpleContinuedFractionPoint<SCF>
{
    fn rational_interval_neighbourhood(&self) -> Subset {
        let (a, b) = self.bounds();
        if a == b {
            Subset::Singleton(a)
        } else {
            Subset::Interval(RationalInterval::new_unchecked(a, b))
        }
    }

    fn refine(&mut self) {
        self.refine();
    }
}
