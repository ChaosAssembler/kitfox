#![cfg_attr(
    any(feature = "lazy_type_alias", feature = "non_lifetime_binders"),
    expect(incomplete_features)
)]
#![cfg_attr(feature = "negative_impls", feature(negative_impls))]
#![cfg_attr(feature = "with_negative_coherence", feature(with_negative_coherence))]
#![cfg_attr(feature = "lazy_type_alias", feature(lazy_type_alias))]
#![cfg_attr(feature = "get_mut_unchecked", feature(get_mut_unchecked))]
#![cfg_attr(feature = "non_lifetime_binders", feature(non_lifetime_binders))]

pub use kitfox_derive::{GetService, HostDefault, NewWithHost};

pub use module::*;
pub use opt_init::*;
pub use preinit::*;
pub use service::*;

mod module;
mod opt_init;
mod preinit;
mod service;
