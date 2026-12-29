use algebraeon_rings::{
    finite_fields::conway_finite_fields::ConwayFiniteFieldInclusion, polynomial::Polynomial,
};
use algebraeon_structures::*;

#[test]
fn conway_inclusion_recovers_every_element_of_f9() {
    let map = ConwayFiniteFieldInclusion::new(3, 2, 4).unwrap();
    for x in map.domain().list_all_elements() {
        let back = map.try_preimage(&map.image(&x)).unwrap();
        assert!(map.domain().equal(&x, &back));
    }
    assert!(map.try_preimage(&Polynomial::var()).is_none());
}
