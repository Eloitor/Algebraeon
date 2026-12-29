use algebraeon_groups::composition_table::group::examples::*;

#[test]
fn subgroup_generators() {
    let g = cyclic_group_structure(3);
    let (_, gens) = g
        .subgroups()
        .into_iter()
        .find(|(h, _)| h.size() == 1)
        .unwrap();
    assert_eq!(gens.size(), 0);
    assert_eq!(gens.generated_subgroup().unwrap().size(), 1);
    for (h, s) in g.normal_subgroups() {
        assert_eq!(s.size(), usize::from(h.size() > 1));
        assert_eq!(s.normal_closure().unwrap().size(), h.size());
    }
}
