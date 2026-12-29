use algebraeon_macros::signature_meta_trait;
use algebraeon_structures::*;
use std::sync::Arc;

#[signature_meta_trait]
trait ReadValue: SetSignature {
    #[allow(async_fn_in_trait)]
    async fn read(self: &Arc<Self>, x: &Self::Elem) -> Self::Elem {
        x.clone()
    }
    #[allow(async_fn_in_trait)]
    async fn flag(self: Arc<Self>) -> bool {
        true
    }
}
impl ReadValue for PrimitiveI32CanonicalStructure {}
#[test]
fn poll_forwarded_calls() {
    use std::task::{Context, Poll, Waker};
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(std::pin::pin!(7i32.read()).poll(&mut cx), Poll::Ready(7));
    assert_eq!(std::pin::pin!(i32::flag()).poll(&mut cx), Poll::Ready(true));
}
