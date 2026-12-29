use algebraeon_combinatorics::golay_codes::extended_binary_golay_code::{
    Point, find_permutations_from_mappings,
};
use algebraeon_structures::*;

#[test]
fn m24_constraints() {
    let p = Point::list_all_elements_ordered();
    let pairs = [0, 0, 1, 2, 3, 4].map(|i| (p[i].clone(), p[i].clone()));
    let solutions = find_permutations_from_mappings(&pairs).unwrap();
    assert_eq!(solutions.len(), 48);
    for perm in &solutions {
        assert!(pairs.iter().all(|(x, y)| perm.image(x) == *y));
    }
    assert!(find_permutations_from_mappings(&pairs[..5]).is_err());
    let mut inconsistent = pairs.clone();
    inconsistent[1].1 = p[5].clone();
    assert!(
        find_permutations_from_mappings(&inconsistent)
            .unwrap()
            .is_empty()
    );
}
