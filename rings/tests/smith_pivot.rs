use algebraeon_rings::matrix::Matrix;
use algebraeon_structures::*;

#[test]
fn smith_pivot() {
    let a = Matrix::<Integer>::from_col(vec![0, 6]);
    let (u, s, v, rank) = a.smith_algorithm();
    assert!(rank == 1 && s == Matrix::from_col(vec![6, 0]));
    assert_eq!(s, Matrix::mul(&Matrix::mul(&u, &a).unwrap(), &v).unwrap());
    for a in [
        Matrix::<Integer>::from_rows(vec![vec![0, 0], vec![0, 3]]),
        Matrix::<Integer>::from_rows(vec![vec![2, 0], vec![0, 0], vec![0, 6]]),
    ] {
        let (u, s, v, rank) = a.smith_algorithm();
        assert_eq!(rank, a.rank());
        assert_eq!(s, Matrix::mul(&Matrix::mul(&u, &a).unwrap(), &v).unwrap());
        assert!(u.inv().is_ok() && v.inv().is_ok());
    }
}
