mod groups;
mod nzq;
mod primitives;
mod product;
mod sets;
mod signatures;

pub use groups::*;
pub use nzq::*;
pub use primitives::*;
pub use sets::*;
pub use signatures::*;

use std::{borrow::Borrow, fmt::Debug};

#[doc(hidden)]
pub use paste::paste as __paste;

#[macro_export]
macro_rules! make_maybe_trait {
    ($name:ident) => {
        $crate::__paste! {
            pub trait [<Maybe $name Signature>]: $crate::SetSignature {
                type [<$name Structure>]: [<$name Signature>] <Elem = Self::Elem>;

                #[allow(clippy::result_unit_err)]
                fn [<$name:snake _structure>](
                    &self
                ) -> Result<Self::[<$name Structure>], ()>;
            }
        }
    };
}
