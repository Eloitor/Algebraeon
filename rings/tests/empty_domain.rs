use algebraeon_rings::linear::finitely_free_module::RingToFinitelyFreeModuleSignature;
use algebraeon_rings::linear::finitely_free_module_linear_transformation::FreeModuleFiniteNumberedBasisLinearTransformation as LinearMap;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure as Basis;
use algebraeon_structures::*;

#[test]
fn empty_domain() {
    let z = Integer::structure();
    let source = z.free_module(Basis::new(0));
    let target = z.free_module(Basis::new(2));
    let f = LinearMap::construct(z, source, target, |_| unreachable!());
    assert!(f.image(&vec![]) == vec![Integer::ZERO, Integer::ZERO]);
    let z = Integer::structure();
    let zero = z.free_module(Basis::new(0));
    let f = LinearMap::construct_bijective(z, zero.clone(), zero, |_| unreachable!());
    assert!(f.image(&vec![]).is_empty());
    assert!(f.preimage(&vec![]).is_empty());
}
