use algebraeon_groups::composition_table::group::examples::cyclic_group_structure;

use algebraeon_groups::composition_table::subset::Subset;
#[test]
fn subgroup_contains_identity() {
    let g = cyclic_group_structure(2);
    let empty = Subset::new_unchecked(&g, Default::default());
    assert!(!empty.is_subgroup());
    assert!(empty.to_subgroup().is_none());
    assert!(Subset::new_unchecked(&g, [g.ident()].into()).is_subgroup());
}
