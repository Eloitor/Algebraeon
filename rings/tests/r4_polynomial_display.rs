use algebraeon_rings::polynomial::Polynomial;
use algebraeon_structures::Integer;

#[test]
fn trailing_zeros_do_not_add_a_leading_plus() {
    let f = Polynomial::<Integer>::from_coeffs(vec![1, 1, 0]);
    assert_eq!(format!("{f}"), "λ+1");
    let g = Polynomial::<Integer>::from_coeffs(vec![2, 0, 0]);
    assert_eq!(format!("{g}"), "2");
}
