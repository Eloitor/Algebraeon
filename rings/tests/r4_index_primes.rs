use algebraeon_rings::{algebraic_number_field::*, polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn two_can_be_inert_split_or_ramified_at_an_index_prime() {
    // All three power bases have even index.
    for (d, expected) in [
        (5, vec![(2, 1)]),
        (17, vec![(1, 1), (1, 1)]),
        (8, vec![(1, 2)]),
    ] {
        let k = Polynomial::<Rational>::from_coeffs(vec![-d, 0, 1])
            .algebraic_number_field()
            .unwrap();
        let order = k.ring_of_integers();
        let ideals = order.ideals();
        let ext = order
            .outbound_roi_to_anf_inclusion()
            .zq_extension()
            .with_ideals();
        let factors = ext.factor_prime_ideal(Natural::TWO).into_factors();
        assert_eq!(factors.len(), expected.len());
        let mut product = ideals.one();
        for (f, (degree, e)) in factors.into_iter().zip(expected) {
            assert_eq!(f.residue_class_degree, degree);
            assert_eq!(f.power, Natural::from(e as u32));
            assert_eq!(ideals.norm(&f.prime_ideal), Natural::from(1u32 << degree));
            product = ideals.mul(&product, &ideals.nat_pow(&f.prime_ideal, &f.power));
        }
        assert!(ideals.equal(&product, &ideals.principal_ideal(&order.from_int(2))));
    }
}
