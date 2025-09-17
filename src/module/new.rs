use std::{
    cell::{Cell, OnceCell},
    rc::Rc,
    sync::{Arc, OnceLock},
};

pub use kitfox_derive::NewWithHost;

pub trait NewWithHost<'h, Host: ?Sized> {
    fn new_with_host(host: &'h Host) -> Self;
}

impl<'h, Host: ?Sized, M> NewWithHost<'h, Host> for Rc<M>
where
    M: NewWithHost<'h, Host>,
{
    fn new_with_host(host: &'h Host) -> Self {
        Self::new(M::new_with_host(host))
    }
}
impl<'h, Host: ?Sized, M> NewWithHost<'h, Host> for Arc<M>
where
    M: NewWithHost<'h, Host>,
{
    fn new_with_host(host: &'h Host) -> Self {
        Self::new(M::new_with_host(host))
    }
}

impl<'h, Host: ?Sized, M> NewWithHost<'h, Host> for OnceCell<M> {
    fn new_with_host(_host: &'h Host) -> Self {
        Self::new()
    }
}
impl<'h, Host: ?Sized, M> NewWithHost<'h, Host> for OnceLock<M> {
    fn new_with_host(_host: &'h Host) -> Self {
        Self::new()
    }
}

impl<'h, Host: ?Sized, M> NewWithHost<'h, Host> for Cell<M>
where
    M: NewWithHost<'h, Host>,
{
    fn new_with_host(host: &'h Host) -> Self {
        Self::new(M::new_with_host(host))
    }
}
