use algebraeon_groups::composition_table::group::examples::*;

#[test]
fn generator_bound() {
    let g = trivial_group_structure();
    let generators = g.small_generating_set(None);
    assert_eq!(generators.size(), 0);
    generators.check_state().unwrap();
}
