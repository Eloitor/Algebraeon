use algebraeon_rings::linear::finitely_free_module::RingToFinitelyFreeModuleSignature;
use algebraeon_rings::matrix::Matrix;
use algebraeon_rings::structure::*;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure as Basis;
use algebraeon_structures::*;

#[test]
fn disjoint_points() {
    let sets = Integer::structure()
        .free_module(Basis::new(1))
        .affine_subsets();
    let p = Matrix::<Integer>::from_row(vec![0]).row_affine_span();
    let q = Matrix::<Integer>::from_row(vec![1]).row_affine_span();
    assert!(sets.intersect(&p, &q).is_empty());
    assert_eq!(sets.intersect(&p, &p).rank(), Some(0));
    let line = Matrix::<Integer>::from_col(vec![0, 1]).row_affine_span();
    assert_eq!(sets.intersect(&q, &line).rank(), Some(0));
}
