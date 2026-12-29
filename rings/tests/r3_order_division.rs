use algebraeon_rings::{algebraic_number_field::*, structure::*};
use algebraeon_structures::*;

#[test]
fn orders_admit_exact_division_by_nonunits() {
    let r = Rational::structure().order(vec![Rational::ONE]).unwrap();
    let two = r.add(&r.one(), &r.one());
    assert_eq!(r.try_divide(&two, &two), Some(r.one()));
    assert_eq!(r.try_divide(&r.zero(), &two), Some(r.zero()));
    assert_eq!(r.try_divide(&r.one(), &two), None);
    assert_eq!(r.try_divide(&two, &r.zero()), None);
}
