use algebraeon_groups::composition_table::group::FiniteGroupMultiplicationTable as Table;
#[test]
fn validate_model_before_indexing() {
    assert!(Table::from_raw_model(vec![0, 1], || 0, |x| x, |x, y| x + y).is_err());
    assert!(Table::from_raw_model(vec![0, 1], || 2, |x| x, |x, y| x ^ y).is_err());
    assert!(Table::from_raw_model(vec![0, 1], || 0, |_| 2, |x, y| x ^ y).is_err());
    assert!(Table::from_raw_model(vec![0, 1], || 0, |x| x, |x, y| x ^ y).is_ok());
}
