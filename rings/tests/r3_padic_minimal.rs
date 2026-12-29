use algebraeon_rings::{polynomial::Polynomial, structure::*};
use algebraeon_structures::*;

#[test]
fn padic_minimal_polynomial_is_monic() {
    let f = Polynomial::<Integer>::from_coeffs(vec![-1, 0, 2]);
    let roots = f.all_padic_roots(&Natural::from(7u32));
    assert_eq!(roots.len(), 2);
    for a in roots {
        assert_eq!(a.min_poly(), f.apply_map(|c| Rational::from(c)).fav_assoc());
    }
}
