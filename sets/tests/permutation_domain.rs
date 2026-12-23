use algebraeon_sets::sets::*;
use algebraeon_structures::*;

#[test]
fn reject_moves_outside_the_set() {
    let two = EnumeratedFiniteSetStructure::new(2).permutations();
    let three = EnumeratedFiniteSetStructure::new(3).permutations();
    let swap = three.new_cycle(vec![0, 2]).unwrap();
    assert!(!two.is_element(&swap));
    assert!(two.new_cycle(vec![0, 2]).is_err());
    assert!(two.new_perm(vec![(0, 2), (2, 0)]).is_err());
    assert!(two.new_perm(vec![(0, 1), (1, 0)]).is_ok());
    let p = i32::structure()
        .const_size_finite_subset([0, 1])
        .const_size_permutations();
    assert!(p.new_cycle(vec![0, 2]).is_err());
    assert!(p.new_perm(vec![(0, 2), (2, 0)]).is_err());
    assert!(p.new_cycle(vec![0, 1]).is_ok());
}
