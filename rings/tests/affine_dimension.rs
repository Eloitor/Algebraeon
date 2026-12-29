use algebraeon_rings::linear::finitely_free_module::RingToFinitelyFreeModuleSignature;
use algebraeon_rings::matrix::Matrix;
use algebraeon_rings::structure::*;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure as Basis;
use algebraeon_structures::*;

#[test]
fn affine_dimension() {
    let line = Integer::structure().free_module(Basis::new(1));
    let p = Matrix::<Integer>::from_row(vec![1, 2]).row_affine_span();
    assert!(!line.affine_subsets().is_element(&p));
    let coset = p.unwrap_to_coset();
    assert!(!line.cosets().is_element(&coset));
    let plane = Integer::structure().free_module(Basis::new(2));
    assert!(plane.cosets().is_element(&coset));
    assert!(plane.affine_subsets().is_element(&coset.into()));
    assert!(
        line.affine_subsets()
            .is_element(&Matrix::<Integer>::zero(0, 1).row_affine_span())
    );
}
