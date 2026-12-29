use algebraeon_rings::polynomial::Polynomial;
use algebraeon_structures::{Integer, Rational};
#[test]
fn disjoint_rays_including_the_cauchy_cutoff() {
    let p = Polynomial::<Integer>::from_coeffs(vec![-2, 0, 1]);
    for n in [4, 5] {
        let a = Rational::from(n);
        assert!(p.real_roots(Some(&a), None, true, false).is_empty());
        assert!(p.real_roots(None, Some(&-&a), false, true).is_empty());
    }
    assert_eq!(
        p.real_roots(Some(&Rational::ONE), None, false, false).len(),
        1
    );
}
