use algebraeon_geometry::{
    ambient_space::AffineSpace, simplex_collection::LabelledSimplexCollection,
};
use algebraeon_structures::{MetaType, Rational};

#[test]
fn reinserting_a_shared_vertex_preserves_its_incident_edges() {
    let line = AffineSpace::new_linear(Rational::structure(), 1);
    let mut complex = line
        .convex_hull(vec![line.vector([0]), line.vector([1]), line.vector([2])])
        .to_simplicial_complex()
        .forget_labels();
    let middle = line.simplex(vec![line.vector([1])]).unwrap();
    let before = complex.interior_and_boundary().into_labelled_simplexes();
    complex.add_simplexes(vec![(middle, ())]);
    assert_eq!(
        complex.interior_and_boundary().into_labelled_simplexes(),
        before
    );
}
