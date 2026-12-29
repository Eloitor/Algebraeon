use algebraeon_geometry::{
    ambient_space::AffineSpace, partial_simplicial_complex::PartialSimplicialComplex,
    simplex_collection::LabelledSimplexCollection, simplicial_complex::SimplicialComplex,
};
use algebraeon_structures::{MetaType, Rational};

#[test]
fn intersections_must_be_faces_of_both_simplices() {
    let p = AffineSpace::new_linear(Rational::structure(), 2);
    let base = p
        .simplex(vec![p.vector([-1, 0]), p.vector([1, 0])])
        .unwrap();
    let stem = p.simplex(vec![p.vector([0, 0]), p.vector([0, 1])]).unwrap();
    let corner = p.simplex(vec![p.vector([1, 0]), p.vector([1, 1])]).unwrap();
    let nested = p.simplex(vec![p.vector([0, 0]), p.vector([1, 0])]).unwrap();
    for (segment, valid) in [(stem, false), (corner, true), (nested, false)] {
        let edges = [base.clone(), segment];
        let closed = edges
            .iter()
            .flat_map(|edge| edge.sub_simplices_not_null())
            .collect();
        assert_eq!(
            PartialSimplicialComplex::try_new(&p, edges.into()).is_ok(),
            valid
        );
        assert_eq!(SimplicialComplex::try_new(&p, closed).is_ok(), valid);
    }
}
