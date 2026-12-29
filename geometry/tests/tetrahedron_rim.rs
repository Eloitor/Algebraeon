use algebraeon_geometry::ambient_space::AffineSpace;
use algebraeon_structures::{MetaType, Rational};

use algebraeon_geometry::simplex_collection::LabelledSimplexCollection;
#[test]
fn remove_a_redundant_vertex_inside_a_tetrahedron_face() {
    let s = AffineSpace::new_linear(Rational::structure(), 3);
    let corners = [[0, 0, 0], [3, 0, 0], [0, 3, 0], [0, 0, 1]].map(|v| s.vector(v));
    let mut pts = vec![s.vector([1, 1, 0])];
    pts.extend(corners.clone());
    let c = s.convex_hull(pts).to_simplicial_complex().forget_labels();
    let expected = s.simplex(corners.into()).unwrap().sub_simplices_not_null();
    assert_eq!(
        c.simplify().into_simplexes(),
        expected.into_iter().collect()
    );
}
