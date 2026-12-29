#[test]
fn inverse_subgroup() {
    use algebraeon_groups::free_group::todd_coxeter::FinitelyGeneratedGroupPresentation;
    for index in 1..=8 {
        for sign in [-1, 1] {
            let mut g = FinitelyGeneratedGroupPresentation::new();
            let a = g.add_generator();
            let mut cosets = g.into_coset_enumerator();
            cosets.add_subgroup_generator(a.pow(sign * index));
            assert_eq!(cosets.enumerate_cosets().0, index as usize);
        }
    }
}
