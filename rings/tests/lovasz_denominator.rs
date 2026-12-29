use algebraeon_rings::matrix::{Matrix, StandardInnerProduct};
use algebraeon_structures::*;

#[test]
fn lovasz_denominator() {
    // Both rows have squared length 5 and their dot product is 2.
    // They satisfy the size bound and the Lovasz condition in either order.
    let a = Matrix::<Integer>::from_rows(vec![vec![2, 1, 0], vec![0, 2, 1]]);
    let dot = StandardInnerProduct::new(Integer::structure());
    let delta = Rational::from_integers(9, 10);
    let (h, b) = a.clone().lll_integral_row_reduction_algorithm(&dot, &delta);
    assert_eq!(h, Matrix::ident(2));
    assert_eq!(b, a);
}
