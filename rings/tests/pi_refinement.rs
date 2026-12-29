use algebraeon_rings::{
    approximation::{RealApproximatePoint, Subset, pi},
    structure::{MetaAdditiveGroupSignature, MetaTryReciprocalSignature},
};
use algebraeon_structures::Rational;

#[test]
fn refining_pi_narrows_the_reciprocal_of_a_small_gap() {
    let x = pi();
    let c = RealApproximatePoint::from_rat("3151/1000".parse::<Rational>().unwrap());
    let inverse = RealApproximatePoint::sub(&c, &x).try_reciprocal().unwrap();
    let mut width = inverse.lock().length();
    let Subset::Interval(mut bounds) = x.lock().rational_interval_neighbourhood() else {
        panic!()
    };
    for _ in 0..8 {
        inverse.lock().refine();
        let next = inverse.lock().length();
        assert!(next < width);
        width = next;
        let Subset::Interval(refined) = x.lock().rational_interval_neighbourhood() else {
            panic!()
        };
        assert!(bounds.a() < refined.a());
        assert!(refined.b() <= bounds.b());
        bounds = refined;
    }
}
