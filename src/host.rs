use std::{rc::Rc, sync::Arc};

pub use kitfox_derive::{HostDefault, HostDefaultArc, HostDefaultRc};

pub use kitfox_derive::host;

pub trait HostDefault: Default + HostDefaultRc + HostDefaultArc {}
impl<T> HostDefault for T where T: Default {}

pub trait HostDefaultRc {
    fn default_rc() -> Rc<Self>;
}
impl<T> HostDefaultRc for T
where
    T: Default,
{
    fn default_rc() -> Rc<Self> {
        Default::default()
    }
}

pub trait HostDefaultArc {
    fn default_arc() -> Arc<Self>;
}
impl<T> HostDefaultArc for T
where
    T: Default,
{
    fn default_arc() -> Arc<Self> {
        Default::default()
    }
}
