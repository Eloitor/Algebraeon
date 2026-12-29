use algebraeon_rings::linear::finitely_free_module::RingToFinitelyFreeModuleSignature;
use algebraeon_rings::matrix::Matrix;
use algebraeon_rings::structure::*;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure;
use algebraeon_structures::*;

#[test]
fn basis_coordinates() {
    let labels = OptionalStructure::new(EnumeratedFiniteSetStructure::new(2));
    let m = Integer::structure().free_module(labels.clone());
    let e = m.basis_element(0);
    let axis = m.submodules().span(vec![&e]);
    assert_eq!(
        axis.into_row_basis_matrix(),
        Matrix::from_row(vec![1, 0, 0])
    );
    assert_eq!(m.basis(), labels.list_all_elements_ordered());
    for (i, v) in m.basis_vecs().iter().enumerate() {
        assert_eq!(v, &m.basis_element(i));
        assert_eq!(m.to_vec(v), *v);
        assert_eq!(FinitelyFreeModuleSignature::to_col(&m, v), m.to_col(v));
    }
}
