use algebraeon_rings::structure::*;
use algebraeon_structures::*;

#[test]
fn zeroth_powers_are_valid_factorizations_of_one() {
    let fs = Integer::structure().factorizations();
    for x in [0, 6, -6] {
        let f = fs.pow(&Integer::from(x).factor(), &Natural::ZERO);
        assert!(fs.is_element(&f));
        assert_eq!(fs.expand(&f), Integer::ONE);
        assert!(f.powers().unwrap().is_empty());
    }
}
