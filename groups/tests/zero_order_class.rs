#[test]
fn zero_order_class() {
    use algebraeon_groups::composition_table::iso_rep::IsomorphismClass::*;
    assert!(Cyclic(0).to_group().is_err());
    assert!(Dihedral(0).to_group().is_err());
    assert!((Cyclic(0) * Cyclic(2)).to_group().is_err());
    assert_eq!(Cyclic(1).to_group().unwrap().size(), 1);
    assert_eq!(Dihedral(1).to_group().unwrap().size(), 2);
}
