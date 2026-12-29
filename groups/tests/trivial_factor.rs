use algebraeon_groups::composition_table::iso_rep::IsomorphismClass::{Cyclic, Trivial};

#[test]
fn trivial_factor() {
    let product = Cyclic(3) * Trivial;
    assert_eq!(product, Cyclic(3));
    assert_eq!(Trivial * Cyclic(3), product);
    assert_eq!(product.to_group().unwrap().size(), 3);
}
