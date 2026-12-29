use algebraeon_rings::linear::finitely_free_module::RingToFinitelyFreeModuleSignature;
use algebraeon_rings::matrix::Matrix;
use algebraeon_rings::structure::*;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure as Basis;
use algebraeon_structures::*;

#[test]
fn lattice_extension() {
    let sub = Integer::structure().free_module(Basis::new(2)).submodules();
    let x = Matrix::<Integer>::from_row(vec![2, 3]).row_span();
    let y = sub.full_submodule();
    let extra = sub.extension_basis(&x, &y);
    let span = sub.add(x.clone(), sub.span(extra));
    assert!(sub.equal(&span, &y));
    let y = Matrix::<Integer>::diag(&[2, 5]).row_span();
    let x = Matrix::<Integer>::from_row(vec![4, 15]).row_span();
    let extra = sub.extension_basis(&x, &y);
    assert_eq!(extra.len(), 1);
    assert!(sub.equal(&sub.add(x, sub.span(extra)), &y));
    assert!(sub.extension_basis(&y, &y).is_empty());
    assert_eq!(sub.extension_basis(&sub.zero_submodule(), &y).len(), 2);
}
