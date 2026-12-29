#[test]
fn merged_cosets() {
    use algebraeon_groups::free_group::todd_coxeter::FinitelyGeneratedGroupPresentation;
    let mut g = FinitelyGeneratedGroupPresentation::new();
    let a = g.add_generator();
    let b = g.add_generator();
    g.add_relation(a.clone());
    g.add_relation(a.pow(2) * &b);
    g.add_relation(&a * (&a * &b).pow(4));
    assert_eq!(g.enumerate_elements().0, 1);
}

#[test]
fn long_relations() {
    use algebraeon_groups::free_group::todd_coxeter::FinitelyGeneratedGroupPresentation;
    let mut g = FinitelyGeneratedGroupPresentation::new();
    let a = g.add_generator();
    g.add_relation(a.pow(100_000));
    g.add_relation(a.pow(100_001));
    assert_eq!(g.enumerate_elements().0, 1);
}
