use algebraeon_groups::examples::symmetric::Cycle;

#[test]
fn cycle_bounds() {
    assert!(Cycle::<3>::new(vec![0, 3]).is_err());
    assert!(Cycle::<0>::new(vec![0]).is_err());
    assert!(Cycle::<3>::new(vec![0, 2]).is_ok());
    assert!(Cycle::<3>::new(vec![2, 2]).is_err());
}
