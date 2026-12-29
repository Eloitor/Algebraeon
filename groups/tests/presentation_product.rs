use algebraeon_groups::free_group::todd_coxeter::FinitelyGeneratedGroupPresentation;
use algebraeon_structures::*;

#[test]
fn presentation_product() {
    let mut p = FinitelyGeneratedGroupPresentation::new();
    let a = p.add_generator();
    let b = p.add_generator();
    p.add_relation(a.pow(7));
    p.add_relation(b.pow(3));
    p.add_two_sided_relation(&b * &a, a.pow(2) * &b);
    let (_, actions) = p.enumerate_elements();
    let g = p.into_finite_group();
    let (x, y) = (actions[0].image(&0), actions[1].image(&0));
    assert_eq!(g.size(), 21);
    assert_eq!(g.mul(y, x), g.mul(g.mul(x, x), y));
    g.check_state().unwrap();
    for action in actions {
        for z in g.elems() {
            assert_eq!(g.mul(action.image(&0), z), action.image(&z));
        }
    }
}
