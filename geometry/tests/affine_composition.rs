use algebraeon_geometry::{affine_subspace::compose_affine_embeddings, ambient_space::AffineSpace};
use algebraeon_structures::{MetaType, Rational};

#[test]
fn composition_preserves_source_and_translates_directions() {
    let plane = AffineSpace::new_linear(Rational::structure(), 2);
    let g =
        plane.affine_subspace_from_affine_span(vec![&plane.vector([1, 2]), &plane.vector([3, 5])]);
    let line = g.embedded_space();
    let f = line.affine_subspace_from_affine_span(vec![&line.vector([2]), &line.vector([5])]);
    let x = f.embedded_space().vector([-1]);
    let expected = g.embed_point(&f.embed_point(&x));
    let empty = compose_affine_embeddings(line.empty_affine_subspace(), g.clone());
    assert_eq!(empty.ambient_space(), &plane);
    assert_eq!(empty.embedded_space().affine_dimension(), 0);

    let h = compose_affine_embeddings(f, g);
    assert_eq!(h.embed_point(&x), expected);
    assert_eq!(h.unembed_point(&expected), Some(x));
}
