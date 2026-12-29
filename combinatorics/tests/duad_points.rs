use algebraeon_combinatorics::outs6::SetToDuadsSignature;
use algebraeon_structures::*;

#[test]
fn duad_points() {
    let d = i32::structure()
        .const_size_finite_subset([0, 1, 2, 3, 4, 5])
        .duads();
    assert!(d.duad(0, 6).is_err());
    assert!(d.duad(-1, 0).is_err());
    let other = i32::structure()
        .const_size_finite_subset([1, 2, 3, 4, 5, 6])
        .duads();
    assert!(!d.is_element(&other.duad(1, 6).unwrap()));
    assert!(d.is_element(&d.duad(5, 0).unwrap()));
}
