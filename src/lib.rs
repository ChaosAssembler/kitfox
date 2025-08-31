#![cfg_attr(feature = "lazy_type_alias", expect(incomplete_features))]
#![cfg_attr(feature = "core_intrinsics", expect(internal_features))]
#![cfg_attr(feature = "likely_unlikely", feature(likely_unlikely))]
#![cfg_attr(feature = "core_intrinsics", feature(core_intrinsics))]
#![cfg_attr(feature = "dropck_eyepatch", feature(dropck_eyepatch))]
#![cfg_attr(feature = "alloc_layout_extra", feature(alloc_layout_extra))]
#![cfg_attr(feature = "layout_for_ptr", feature(layout_for_ptr))]
#![cfg_attr(feature = "negative_impls", feature(negative_impls))]
#![cfg_attr(feature = "with_negative_coherence", feature(with_negative_coherence))]
#![cfg_attr(feature = "lazy_type_alias", feature(lazy_type_alias))]
#![cfg_attr(feature = "get_mut_unchecked", feature(get_mut_unchecked))]
#![cfg_attr(feature = "arc_is_unique", feature(arc_is_unique))]

pub use kitfox_derive::{GetService, HostDefault, NewWithHost};

pub use module::*;
pub use opt_init::*;
pub use preinit::*;
pub use service::*;

mod module;
mod opt_init;
mod preinit;
mod service;
