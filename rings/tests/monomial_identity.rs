use algebraeon_groups::examples::c2::C2;
use algebraeon_rings::finite_fields::quaternary_field::QuaternaryField as F4;
use algebraeon_rings::linear::const_finitely_free_module::ConstFinitelyFreeModuleStructure;
use algebraeon_rings::linear::monomial_transformations::*;
use algebraeon_sets::sets::ConstSizeEnumeratedFiniteSetStructure;
use algebraeon_structures::*;

#[test]
fn monomial_identity() {
    let v = ConstFinitelyFreeModuleStructure::new(
        ConstSizeEnumeratedFiniteSetStructure::<2>::new(),
        F4::structure(),
    );
    let m = v.monomial_transformations();
    let swap = m
        .basis_permutations()
        .new_cycle(m.basis().list_all_elements())
        .unwrap();
    let a = m.new_permutation_then_scalars(&[F4::One, F4::Alpha].into(), &swap);
    let g = v.galois_monomial_transformations();
    let t = g.new_monomial_transformation(&a);
    assert!(g.equal(&g.compose(&g.identity(), &t), &t));
    assert!(g.equal(&g.compose(&g.inverse(&t), &t), &g.identity()));
    let action = v.galois_monomial_transformation_action();
    let v0 = [F4::One, F4::Zero].into();
    for aut in [C2::Identity, C2::Flip] {
        let s = g.new_galois_automorphism(&aut);
        assert!(v.equal(
            &action.apply(&g.compose(&s, &t), &v0),
            &action.apply(&s, &action.apply(&t, &v0))
        ));
    }
}
