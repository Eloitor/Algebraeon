use algebraeon_rings::structure::*;
use algebraeon_structures::*;

use algebraeon_rings::approximation::{RealApproximatePoint, e};
use std::{sync::mpsc, thread, time::Duration};
#[test]
fn measure_sum_with_shared_operand() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let x = e();
        let sum = RealApproximatePoint::add(&x, &x);
        tx.send(sum.lock().length()).unwrap();
    });
    assert_eq!(
        rx.recv_timeout(Duration::from_secs(3)).unwrap(),
        Rational::from(2)
    );
}
