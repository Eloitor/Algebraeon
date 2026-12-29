use algebraeon_rings::isolated_algebraic::RealAlgebraic;
use algebraeon_rings::matrix::*;
use algebraeon_rings::structure::*;
use algebraeon_structures::*;

#[test]
fn weighted_norm() {
    let gram = SymmetricMatrix::construct(1, |_, _| RealAlgebraic::structure().from_int(4));
    let dot = RealSymmetricInnerProduct::new(RealAlgebraic::structure(), gram);
    let q = Matrix::<RealAlgebraic>::ident(1).gram_schmidt_row_orthonormalization(&dot);
    let v = q.get_row(0);
    assert!(dot.inner_product(&v, &v) == RealAlgebraic::one());
}
