use algebraeon_rings::algebraic_number_field::*;
use algebraeon_structures::*;

#[test]
fn checked_order_constructors_reject_invalid_bases() {
    let k = Rational::structure();
    for basis in [vec![], vec![Rational::ZERO], vec![Rational::ONE; 2]] {
        assert!(k.order(basis.clone()).is_err());
        assert!(OrderWithBasis::new_maximal(k.clone(), basis).is_err());
    }
    assert!(k.order(vec![Rational::ONE]).is_ok());
}
