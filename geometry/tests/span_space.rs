use algebraeon_geometry::ambient_space::AffineSpace;
use algebraeon_structures::{MetaType, Rational};

#[test]
fn validate_embedding_points_before_testing_independence() {
    let a = AffineSpace::new_linear(Rational::structure(), 1);
    let b = AffineSpace::new_linear(Rational::structure(), 1);
    assert!(
        a.affine_subspace_from_affine_independent_span(vec![b.vector([0])])
            .is_err()
    );
    assert!(
        a.affine_subspace_from_affine_independent_span(vec![a.vector([0])])
            .is_ok()
    );
}

#[test]
fn validate_directions_before_vector_addition() {
    let a = AffineSpace::new_linear(Rational::structure(), 1);
    let b = AffineSpace::new_linear(Rational::structure(), 1);
    assert!(
        a.affine_subspace_from_root_and_linear_independent_span(
            &a.vector([0]),
            vec![&b.vector([1])]
        )
        .is_err()
    );
    assert!(
        a.affine_subspace_from_root_and_linear_independent_span(&b.vector([0]), vec![])
            .is_err()
    );
}
