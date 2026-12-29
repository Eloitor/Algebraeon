use algebraeon_rings::{num_theory::natural_factorization::IsPrimitiveRootResult, structure::*};
use algebraeon_structures::*;

#[test]
fn one_does_not_generate_both_units_modulo_zero() {
    let fs = Natural::structure().factorizations();
    let modulus = Natural::ZERO.factor();
    assert_eq!(fs.euler_totient(&modulus), Natural::TWO);
    assert_eq!(
        fs.is_primitive_root(&Natural::ONE, &modulus),
        IsPrimitiveRootResult::No
    );
    assert_eq!(
        fs.is_primitive_root(&Natural::TWO, &modulus),
        IsPrimitiveRootResult::NonUnit
    );
    assert_eq!(
        fs.is_primitive_root(&Natural::ONE, &Natural::TWO.factor()),
        IsPrimitiveRootResult::Yes
    );
}
