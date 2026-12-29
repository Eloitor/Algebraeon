use algebraeon_rings::linear::finitely_free_module::RingToFinitelyFreeModuleSignature;
use algebraeon_rings::linear::finitely_free_module_linear_transformation::FreeModuleFiniteNumberedBasisLinearTransformation as LinearMap;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure;
use algebraeon_structures::*;

#[test]
fn integer_surjection() {
    let z = Integer::structure();
    let line = z.free_module(EnumeratedFiniteSetStructure::new(1));
    let plane = z.free_module(EnumeratedFiniteSetStructure::new(2));
    // The columns 2 and 3 generate the unit ideal even though neither is a unit.
    LinearMap::construct_surjective(z.clone(), plane, line.clone(), |i| {
        vec![Integer::from(i + 2)]
    });
    LinearMap::construct_injective(z.clone(), line.clone(), line.clone(), |_| {
        vec![Integer::TWO]
    });
    assert!(
        std::panic::catch_unwind(|| LinearMap::construct_bijective(
            z,
            line.clone(),
            line,
            |_| vec![Integer::TWO]
        ))
        .is_err()
    );
}
