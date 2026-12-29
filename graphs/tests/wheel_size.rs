use algebraeon_graphs::examples::WheelGraph;

#[test]
fn wheel_size() {
    let last = usize::MAX / 2 + 1;
    assert_eq!(WheelGraph::new(last).unwrap().edge_count(), usize::MAX - 1);
    assert!(WheelGraph::new(last + 1).is_err());
}
