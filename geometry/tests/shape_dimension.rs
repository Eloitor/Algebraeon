use algebraeon_geometry::{parse::parse_shape, simplex_collection::LabelledSimplexCollection};

#[test]
fn empty_hulls_inherit_the_dimension_of_the_expression() {
    for input in [
        "ConvexHull() | (2,3)",
        "(2,3) | (ConvexHull() & ConvexHull())",
        "(2,3) \\ ConvexHull()",
    ] {
        let shape = parse_shape(input);
        assert_eq!(shape.ambient_space().linear_dimension(), Some(2));
        let points = shape.into_simplexes();
        assert_eq!(points.len(), 1);
        let point = points.iter().next().unwrap();
        assert_eq!(point.point(0), &point.ambient_space().vector([2, 3]));
    }
    assert!(parse_shape("ConvexHull() & (2,3)").simplexes().is_empty());
}
