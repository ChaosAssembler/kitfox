#![cfg_attr(feature = "checked_type_aliases", expect(incomplete_features))]
#![cfg_attr(feature = "negative_impls", feature(negative_impls))]
#![cfg_attr(feature = "with_negative_coherence", feature(with_negative_coherence))]
#![cfg_attr(feature = "checked_type_aliases", feature(checked_type_aliases))]
#![cfg_attr(feature = "get_mut_unchecked", feature(get_mut_unchecked))]
#![cfg_attr(feature = "layout_for_ptr", feature(layout_for_ptr))]
#![cfg_attr(feature = "ptr_alignment_type", feature(ptr_alignment_type))]

#[cfg(feature = "negative_impls")]
macro_rules! experimental_syntax {
    ($($t:tt)*) => {
        $($t)*
    };
}

pub use host::*;
pub use module::*;
pub use opt_init::*;
pub use preinit::*;
pub use service::*;

mod host;
mod module;
mod opt_init;
mod preinit;
mod scope;
mod service;
