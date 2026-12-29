use algebraeon_groups::free_group::todd_coxeter::FinitelyGeneratedGroupElement;

#[test]
fn word_power() {
    let e = FinitelyGeneratedGroupElement::identity();
    assert_eq!(e.pow(isize::MIN), e);
    assert_eq!(e.pow(isize::MAX), e);
}
