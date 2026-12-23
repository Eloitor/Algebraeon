use algebraeon_sets::sets::*;
use algebraeon_structures::*;

#[test]
fn array_order_matches_rank() {
    let domain = i32::structure().const_size_finite_subset([0, 1]);
    let fs = domain.const_size_functions_to(&OptionalStructure::new(domain.clone()));
    for (i, f) in fs.list_all_elements_ordered().iter().enumerate() {
        assert_eq!(fs.element_to_enumeration(f), Natural::from(i));
    }
}
