use algebraeon_sets::sets::*;
use algebraeon_structures::*;

#[test]
fn product_order_matches_rank() {
    let s = OptionalStructure::new(EnumeratedFiniteSetStructure::new(2));
    let p = CartesianProductSetStructure::new(s.clone(), s);
    for (i, x) in p.list_all_elements_ordered().iter().enumerate() {
        assert_eq!(p.element_to_enumeration(x), Natural::from(i));
    }
}
