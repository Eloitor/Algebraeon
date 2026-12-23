use algebraeon_groups::composition_table::group::examples::cyclic_group_structure;

use algebraeon_groups::composition_table::partition::GroupPartition;
#[test]
fn validate_classes() {
    let g = cyclic_group_structure(2);
    for classes in [
        vec![],
        vec![[0].into()],
        vec![[0, 1].into(), [1].into()],
        vec![[0, 1].into(), [].into()],
        vec![[0, 1, 2].into()],
    ] {
        assert!(GroupPartition::from_subsets(&g, classes).is_err());
    }
    assert!(GroupPartition::from_subsets(&g, vec![[1].into(), [0].into()]).is_ok());
}
