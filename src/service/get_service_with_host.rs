use std::{cell::OnceCell, sync::OnceLock};
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
use std::{
    rc::{self, Rc},
    sync::{self, Arc},
};

use crate::NewWithHost;

#[cfg(feature = "negative_impls")]
use super::GetService;

pub trait GetServiceWithHost<'service, 'host, Service, Host: ?Sized> {
    fn get_service_with_host(&'service self, host: &'host Host) -> Service;
}
pub trait GetServiceWithHostMut<'service, 'host, Service, Host: ?Sized> {
    fn get_service_with_host_mut(&'service mut self, host: &'host Host) -> Service;
}

#[cfg(all(feature = "negative_impls", feature = "with_negative_coherence"))]
impl<'s, 'h, S, H: ?Sized, M: ?Sized> GetServiceWithHost<'s, 'h, S, H> for M
where
    M: GetService<'s, S>,
{
    fn get_service_with_host(&'s self, _host: &'h H) -> S {
        self.get_service()
    }
}

#[cfg(feature = "negative_impls")]
experimental_syntax!(
    impl<'s, S, M> !GetService<'s, S> for OnceCell<M> {}
);
impl<'s, 'h, S, H: ?Sized, M> GetServiceWithHost<'s, 'h, S, H> for OnceCell<M>
where
    M: GetServiceWithHost<'s, 'h, S, H> + NewWithHost<'h, H>,
{
    fn get_service_with_host(&'s self, host: &'h H) -> S {
        self.get_or_init(|| M::new_with_host(host))
            .get_service_with_host(host)
    }
}

#[cfg(feature = "negative_impls")]
experimental_syntax!(
    impl<'s, S, M> !GetService<'s, S> for OnceLock<M> {}
);
impl<'s, 'h, S, H: ?Sized, M> GetServiceWithHost<'s, 'h, S, H> for OnceLock<M>
where
    M: GetServiceWithHost<'s, 'h, S, H> + NewWithHost<'h, H>,
{
    fn get_service_with_host(&'s self, host: &'h H) -> S {
        self.get_or_init(|| M::new_with_host(host))
            .get_service_with_host(host)
    }
}

#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
pub trait RcGetServiceWithHost<'service, 'host, Service, Host: ?Sized> {
    fn rc_get_service_with_host(self: &'service Rc<Self>, host: &'host Host) -> Service;
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, M: ?Sized, S, H> GetServiceWithHost<'s, 'h, S, H> for Rc<M>
where
    M: RcGetServiceWithHost<'s, 'h, S, H>,
{
    fn get_service_with_host(&'s self, host: &'h H) -> S {
        self.rc_get_service_with_host(host)
    }
}

#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
pub trait ArcGetServiceWithHost<'service, 'host, Service, Host: ?Sized> {
    fn arc_get_service_with_host(self: &'service Arc<Self>, host: &'host Host) -> Service;
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, M: ?Sized, S, H: ?Sized> GetServiceWithHost<'s, 'h, S, H> for Arc<M>
where
    M: ArcGetServiceWithHost<'s, 'h, S, H>,
{
    fn get_service_with_host(&'s self, host: &'h H) -> S {
        self.arc_get_service_with_host(host)
    }
}

#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
pub trait RcWeakGetServiceWithHost<'service, 'host, Service, Host: ?Sized> {
    fn rc_weak_get_service_with_host(this: &'service rc::Weak<Self>, host: &'host Host) -> Service;
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, M: ?Sized, S, H: ?Sized> GetServiceWithHost<'s, 'h, S, H> for rc::Weak<M>
where
    M: RcWeakGetServiceWithHost<'s, 'h, S, H>,
{
    fn get_service_with_host(&'s self, host: &'h H) -> S {
        M::rc_weak_get_service_with_host(self, host)
    }
}

#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
pub trait ArcWeakGetServiceWithHost<'service, 'host, Service, Host: ?Sized> {
    fn arc_weak_get_service_with_host(
        this: &'service sync::Weak<Self>,
        host: &'host Host,
    ) -> Service;
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, M: ?Sized, S, H: ?Sized> GetServiceWithHost<'s, 'h, S, H> for sync::Weak<M>
where
    M: ArcWeakGetServiceWithHost<'s, 'h, S, H>,
{
    fn get_service_with_host(&'s self, host: &'h H) -> S {
        M::arc_weak_get_service_with_host(self, host)
    }
}
