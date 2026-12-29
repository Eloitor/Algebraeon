use algebraeon_rings::algebraic_number_field::QuadraticNumberFieldStructure;
use algebraeon_rings::linear::const_finitely_free_module::ConstFinitelyFreeModuleStructure as Fixed;
use algebraeon_rings::linear::monomial_transformations::*;
use algebraeon_rings::structure::*;
use algebraeon_sets::sets::ConstSizeEnumeratedFiniteSetStructure as Labels;
use algebraeon_structures::*;

#[test]
fn monomial_scalar_ring() {
    let k = QuadraticNumberFieldStructure::new(2.into()).unwrap();
    let v = Fixed::new(Labels::<1>::new(), k.clone());
    let w = Fixed::new(Labels::<1>::new(), k.roi());
    let half = k.from_rat(&Rational::from_integers(1, 2));
    let t = v.monomial_transformations().new_scalars(&[half].into());
    assert!(v.monomial_transformations().is_element(&t));
    assert!(!w.monomial_transformations().is_element(&t));
    assert!(
        w.monomial_transformations()
            .is_element(&v.monomial_transformations().identity())
    );
}
