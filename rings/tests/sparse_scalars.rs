use algebraeon_rings::linear::ordered_set_free_module::FreeModuleOverOrderedSetStructure;
use algebraeon_rings::quaternion_algebra::QuaternionAlgebraStructure;
use algebraeon_rings::structure::*;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure;
use algebraeon_structures::*;

#[test]
fn sparse_scalars() {
    let h = QuaternionAlgebraStructure::new(Rational::structure(), -Rational::ONE, -Rational::ONE);
    let m = FreeModuleOverOrderedSetStructure::new(EnumeratedFiniteSetStructure::new(1), h.clone());
    let e = m.from_component(&0, &h.one());
    let v = m.scalar_mul(&m.scalar_mul(&e, &h.j()), &h.i());
    assert!(m.equal(&v, &m.scalar_mul(&e, &h.k())));
    assert!(m.scalar_mul(&v, &h.zero()).is_empty());
}
