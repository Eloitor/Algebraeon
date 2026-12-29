use algebraeon_geometry::{
    ambient_space::AffineSpace, simplex_collection::LabelledSimplexCollection,
    simplicial_disjoint_union::SimplicialDisjointUnion,
};
use algebraeon_structures::{MetaType, Rational};

#[test]
fn distinguish_crossing_segments_from_boundary_contact() {
    let p = AffineSpace::new_linear(Rational::structure(), 2);
    let segment = |a, b| p.simplex(vec![p.vector(a), p.vector(b)]).unwrap();
    let horizontal = segment([-1, 0], [1, 0]);
    let crossing = segment([0, -1], [0, 1]);
    let touching = segment([0, 0], [0, 1]);
    assert!(SimplicialDisjointUnion::try_new(&p, [horizontal.clone(), crossing].into()).is_err());
    let pair = [horizontal, touching].into();
    let union = SimplicialDisjointUnion::try_new(&p, pair).unwrap();
    assert_eq!(union.forget_labels().simplexes().len(), 2);
}

#[test]
fn a_segment_can_lie_on_a_triangle_boundary() {
    let p = AffineSpace::new_linear(Rational::structure(), 2);
    let triangle = p
        .simplex(vec![p.vector([0, 0]), p.vector([2, 0]), p.vector([0, 2])])
        .unwrap();
    let half = p.simplex(vec![p.vector([0, 0]), p.vector([1, 0])]).unwrap();
    let union = SimplicialDisjointUnion::try_new(&p, [triangle, half].into()).unwrap();
    assert_eq!(union.forget_labels().simplexes().len(), 2);
}
