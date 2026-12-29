use algebraeon_rings::{
    num_theory::modulo::montgomery::MontgomeryModuloOddStructure, structure::*,
};

#[test]
fn montgomery_radix_is_strictly_greater_than_one() {
    let ring = MontgomeryModuloOddStructure::new_unchecked(1);
    assert_eq!(ring.r(), 2);
    assert_eq!(ring.one(), ring.zero());
    assert_eq!(ring.try_reciprocal(&ring.zero()), Some(ring.zero()));
    for n in [3, 5, 7, 9] {
        assert_eq!(
            MontgomeryModuloOddStructure::new_unchecked(n).r(),
            n.next_power_of_two()
        );
    }
}
