use algebraeon_rings::{isolated_algebraic::PAdicAlgebraicStructure, polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn polynomial_coefficients_must_belong_to_the_base_ring() {
    let k = PAdicAlgebraicStructure::new(5u32.into());
    let other = PAdicAlgebraicStructure::new(7u32.into());
    for (c, valid) in [(k.one(), true), (other.one(), false)] {
        let p = Polynomial::from_coeffs(vec![k.one(), c.clone()]);
        assert_eq!(k.polynomials().is_element(&p), valid);
        let q = MultiPolynomial::constant(c);
        assert_eq!(k.multivariable_polynomials().is_element(&q), valid);
    }
}
