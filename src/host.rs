use std::{rc::Rc, sync::Arc};

pub use kitfox_derive::HostDefault;

pub trait HostDefault: Default {
    fn default_rc() -> Rc<Self>;
    fn default_arc() -> Arc<Self>;
}
