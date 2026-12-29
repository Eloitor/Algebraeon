use algebraeon_rings::linear::finitely_free_module::RingToFinitelyFreeModuleSignature;
use algebraeon_rings::matrix::*;
use algebraeon_rings::structure::*;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure;
use algebraeon_structures::*;

#[test]
fn vanished_pivot() {
    let f = Integer::structure().quotient_field(Integer::TWO).unwrap();
    let line = f.free_module(EnumeratedFiniteSetStructure::new(1));
    let a = Matrix::<Integer>::from_row(vec![2]);
    assert!(!line.submodules().is_element(&a.clone().row_span()));
    let reduced = f.matrix_structure().row_span(a);
    assert!(line.submodules().is_element(&reduced));
    assert_eq!(reduced.rank(), 0);
    assert!(line.submodules().is_element(&line.improper_submodule()));
}
