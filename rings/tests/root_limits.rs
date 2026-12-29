use algebraeon_rings::{
    isolated_algebraic::polynomial::{Interleave, SquarefreePolyRealRoots},
    polynomial::Polynomial,
};
use algebraeon_structures::{Integer, Rational};

#[test]
fn opposite_roots_from_separate_searches_are_distinct() {
    let p = Polynomial::<Integer>::from_coeffs(vec![-2, 0, 1]);
    let neg = p.real_roots(None, Some(&Rational::ZERO), false, false);
    let pos = p.real_roots(Some(&Rational::ZERO), None, false, false);
    assert!(neg[0] < pos[0]);
    let both = p.all_real_roots();
    assert_eq!(neg[0], both[0]);
    assert_eq!(pos[0], both[1]);
}

#[test]
fn separation_respects_search_limits_and_included_endpoints() {
    let p = Polynomial::<Integer>::from_coeffs(vec![-1, 0, 1]);
    let mut l = p
        .clone()
        .real_roots_squarefree(None, Some(&Rational::ZERO), false, false);
    let mut r = p
        .clone()
        .real_roots_squarefree(Some(&Rational::ZERO), None, false, false);
    assert_eq!(
        SquarefreePolyRealRoots::separate(&mut l, &mut r),
        Ok(vec![(Interleave::First, 0), (Interleave::Second, 0)])
    );
    let mut edge = p.real_roots_squarefree(Some(&Rational::ONE), None, true, false);
    assert!(SquarefreePolyRealRoots::separate(&mut edge.clone(), &mut edge).is_err());
}
