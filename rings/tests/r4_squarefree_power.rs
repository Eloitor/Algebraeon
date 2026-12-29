use algebraeon_rings::{num_theory::modulo::const_naive::Modulo, polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn squarefree_powers_preserve_the_scalar_and_empty_product() {
    let f = Polynomial::<Modulo<5>>::from_coeffs(vec![0, 2]);
    let s = f.factorize_monic().unwrap().factorize_squarefree();
    assert_eq!(
        s.clone()
            .pow(&Natural::TWO)
            .into_monic_factored()
            .into_polynomial(),
        f.nat_pow(&Natural::TWO)
    );
    let identity = s.pow(&Natural::ZERO);
    assert_eq!(identity.num_squarefree_factors(), 0);
    assert!(identity.is_squarefree());
    assert_eq!(
        identity.into_monic_factored().into_polynomial(),
        Polynomial::one()
    );
}
