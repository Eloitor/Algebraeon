use algebraeon_rings::num_theory::modulo::quadratic_symbols::QuadraticSymbolValue::*;
use algebraeon_structures::Natural;

#[test]
fn every_symbol_to_power_zero_is_positive() {
    for symbol in [Zero, Pos, Neg] {
        assert_eq!(symbol.nat_pow(&Natural::ZERO), Pos);
        assert_eq!(symbol.nat_pow(&Natural::ONE), symbol);
    }
}
