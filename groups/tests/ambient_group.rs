use algebraeon_groups::composition_table::group::examples::*;
use algebraeon_groups::composition_table::subset::Subset;

#[test]
fn ambient_group() {
    let c = cyclic_group_structure(4);
    let v = klein_four_structure();
    let a = Subset::new_unchecked(&c, [0, 1, 2, 3].into());
    let b = Subset::new_unchecked(&v, [0, 1, 2, 3].into());
    assert!(a == a.clone());
    assert!(a.to_subgroup() != b.to_subgroup());
    assert!(a != b);
}
