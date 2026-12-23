use algebraeon_sets::sets::*;
use algebraeon_structures::*;

#[test]
fn powerset_members_and_ranks() {
    let s = OptionalStructure::new(EnumeratedFiniteSetStructure::new(2));
    let p = s.finite_subsets();
    assert!(p.list_all_elements().iter().all(|x| p.is_element(x)));
    let all = p.list_all_elements_ordered();
    assert_eq!(all.len(), 8);
    for (i, x) in all.iter().enumerate() {
        assert!(p.is_element(x));
        assert_eq!(p.element_to_enumeration(x), Natural::from(i));
    }
}
