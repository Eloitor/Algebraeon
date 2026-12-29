use algebraeon_rings::matrix::Matrix;
use algebraeon_structures::*;

#[test]
fn zero_content() {
    for (r, c) in [(2, 3), (0, 3), (2, 0), (0, 0)] {
        let (content, p) = Matrix::<Rational>::zero(r, c).factor_primitive_fof();
        assert_eq!(content, Rational::ZERO);
        assert_eq!((p.rows(), p.cols()), (r, c));
        assert_eq!(p, Matrix::<Integer>::zero(r, c));
    }
    let a = Matrix::<Rational>::from_row(vec![4, 6]);
    assert_eq!(
        a.factor_primitive_fof(),
        (Rational::from(2), Matrix::from_row(vec![2, 3]))
    );
}
