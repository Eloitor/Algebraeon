use algebraeon_rings::isolated_algebraic::ComplexAlgebraic;
use algebraeon_rings::isolated_algebraic::RealAlgebraic;
use algebraeon_rings::matrix::*;
use algebraeon_structures::*;

#[test]
fn jordan_chains() {
    let a = Matrix::<Rational>::from_rows(vec![
        vec![0, 0, 0, 0],
        vec![1, 0, 0, 0],
        vec![1, 0, 0, 0],
        vec![0, 1, 0, 0],
    ]);
    let (j, b) = MatrixStructure::new(ComplexAlgebraic::structure()).jordan_algorithm(&a);
    assert!(j.matrix().rows() == 4 && b.cols() == 4);
    assert_eq!(b.rank(), 4);
    let a = a.apply_map(|x| ComplexAlgebraic::Real(RealAlgebraic::Rational(x.clone())));
    assert_eq!(
        Matrix::mul(&a, &b).unwrap(),
        Matrix::mul(&b, &j.matrix()).unwrap()
    );
    assert_eq!(j.matrix().rank(), 2);
    assert_eq!(Matrix::mul(&j.matrix(), &j.matrix()).unwrap().rank(), 1);
}
