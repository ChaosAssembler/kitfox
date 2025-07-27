pub use kitfox_derive::{GetService, HostDefault, NewWithHost};

pub use get_service::{ArcGetService, GetService, RcGetService};
pub use module::{InitWithHost, NewWithHost};

mod get_service;
mod module;
