mod get_service;
mod get_service_with_host;

use std::{
    rc::{self, Rc},
    sync::{self, Arc},
};

pub use kitfox_derive::service;

pub use get_service::*;
pub use get_service_with_host::*;

#[cfg(any(
    not(feature = "non_lifetime_binders"),
    all(feature = "negative_impls", feature = "with_negative_coherence")
))]
pub trait Service:
    for<'s> GetService<'s, &'s Self>
    + for<'s> GetServiceMut<'s, &'s mut Self>
    + for<'s> RcGetService<'s, Rc<Self>>
    + for<'s> ArcGetService<'s, Arc<Self>>
    + for<'s> RcGetService<'s, rc::Weak<Self>>
    + for<'s> ArcGetService<'s, sync::Weak<Self>>
    + for<'s> RcWeakGetService<'s, rc::Weak<Self>>
    + for<'s> ArcWeakGetService<'s, sync::Weak<Self>>
{
}
#[cfg(all(
    feature = "non_lifetime_binders",
    not(all(feature = "negative_impls", feature = "with_negative_coherence"))
))]
pub trait Service:
    for<'s> GetService<'s, &'s Self>
    + for<'s> GetServiceMut<'s, &'s mut Self>
    + for<'s> RcGetService<'s, Rc<Self>>
    + for<'s> ArcGetService<'s, Arc<Self>>
    + for<'s> RcGetService<'s, rc::Weak<Self>>
    + for<'s> ArcGetService<'s, sync::Weak<Self>>
    + for<'s> RcWeakGetService<'s, rc::Weak<Self>>
    + for<'s> ArcWeakGetService<'s, sync::Weak<Self>>
    + for<'s, 'h, H> GetServiceWithHost<'s, 'h, &'s Self, H>
    + for<'s, 'h, H> RcGetServiceWithHost<'s, 'h, &'s Self, H>
    + for<'s, 'h, H> RcGetServiceWithHost<'s, 'h, Rc<Self>, H>
    + for<'s, 'h, H> ArcGetServiceWithHost<'s, 'h, &'s Self, H>
    + for<'s, 'h, H> ArcGetServiceWithHost<'s, 'h, Arc<Self>, H>
    + for<'s, 'h, H> RcGetServiceWithHost<'s, 'h, rc::Weak<Self>, H>
    + for<'s, 'h, H> ArcGetServiceWithHost<'s, 'h, sync::Weak<Self>, H>
    + for<'s, 'h, H> RcWeakGetServiceWithHost<'s, 'h, rc::Weak<Self>, H>
    + for<'s, 'h, H> ArcWeakGetServiceWithHost<'s, 'h, sync::Weak<Self>, H>
{
}

impl<'s, S: Service + ?Sized> GetService<'s, &'s S> for S {
    fn get_service(&'s self) -> &'s S {
        self
    }
}
impl<'s, S: Service + ?Sized> GetServiceMut<'s, &'s mut S> for S {
    fn get_service_mut(&'s mut self) -> &'s mut S {
        self
    }
}

#[cfg(feature = "negative_impls")]
experimental_syntax!(
    impl<'s, S: Service + ?Sized> !GetService<'s, Rc<S>> for S {}
);
#[cfg(all(feature = "negative_impls", feature = "with_negative_coherence"))]
impl<'s, S: Service + ?Sized> RcGetService<'s, Rc<S>> for S {
    fn rc_get_service(self: &'s Rc<Self>) -> Rc<S> {
        self.clone()
    }
}

#[cfg(feature = "negative_impls")]
experimental_syntax!(
    impl<'s, S: Service + ?Sized> !GetService<'s, Arc<S>> for S {}
);
#[cfg(all(feature = "negative_impls", feature = "with_negative_coherence"))]
impl<'s, S: Service + ?Sized> ArcGetService<'s, Arc<S>> for S {
    fn arc_get_service(self: &'s Arc<Self>) -> Arc<S> {
        self.clone()
    }
}

#[cfg(feature = "negative_impls")]
experimental_syntax!(
    impl<'s, S: Service + ?Sized> !GetService<'s, rc::Weak<S>> for S {}
);
#[cfg(all(feature = "negative_impls", feature = "with_negative_coherence"))]
impl<'s, S: Service + ?Sized> RcGetService<'s, rc::Weak<S>> for S {
    fn rc_get_service(self: &'s Rc<Self>) -> rc::Weak<S> {
        Rc::downgrade(self)
    }
}

#[cfg(feature = "negative_impls")]
experimental_syntax!(
    impl<'s, S: Service + ?Sized> !GetService<'s, sync::Weak<S>> for S {}
);
#[cfg(all(feature = "negative_impls", feature = "with_negative_coherence"))]
impl<'s, S: Service + ?Sized> ArcGetService<'s, sync::Weak<S>> for S {
    fn arc_get_service(self: &'s Arc<Self>) -> sync::Weak<S> {
        Arc::downgrade(self)
    }
}

impl<'s, S: Service + ?Sized> RcWeakGetService<'s, rc::Weak<S>> for S {
    fn rc_weak_get_service(this: &'s rc::Weak<Self>) -> rc::Weak<S> {
        this.clone()
    }
}
impl<'s, S: Service + ?Sized> ArcWeakGetService<'s, sync::Weak<S>> for S {
    fn arc_weak_get_service(this: &'s sync::Weak<Self>) -> sync::Weak<S> {
        this.clone()
    }
}

#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> GetServiceWithHost<'s, 'h, &'s S, H> for S {
    fn get_service_with_host(&'s self, _host: &'h H) -> &'s S {
        self
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> RcGetServiceWithHost<'s, 'h, &'s S, H> for S {
    fn rc_get_service_with_host(self: &'s Rc<Self>, _host: &'h H) -> &'s S {
        self
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> RcGetServiceWithHost<'s, 'h, Rc<S>, H> for S {
    fn rc_get_service_with_host(self: &'s Rc<Self>, _host: &'h H) -> Rc<S> {
        self.clone()
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> ArcGetServiceWithHost<'s, 'h, &'s S, H> for S {
    fn arc_get_service_with_host(self: &'s Arc<Self>, _host: &'h H) -> &'s S {
        self
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> ArcGetServiceWithHost<'s, 'h, Arc<S>, H> for S {
    fn arc_get_service_with_host(self: &'s Arc<Self>, _host: &'h H) -> Arc<S> {
        self.clone()
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> RcGetServiceWithHost<'s, 'h, rc::Weak<S>, H> for S {
    fn rc_get_service_with_host(self: &'s Rc<Self>, _host: &'h H) -> rc::Weak<S> {
        Rc::downgrade(self)
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> ArcGetServiceWithHost<'s, 'h, sync::Weak<S>, H> for S {
    fn arc_get_service_with_host(self: &'s Arc<Self>, _host: &'h H) -> sync::Weak<S> {
        Arc::downgrade(self)
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> RcWeakGetServiceWithHost<'s, 'h, rc::Weak<S>, H>
    for S
{
    fn rc_weak_get_service_with_host(this: &'s rc::Weak<Self>, _host: &'h H) -> rc::Weak<S> {
        this.clone()
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S: Service + ?Sized, H: ?Sized> ArcWeakGetServiceWithHost<'s, 'h, sync::Weak<S>, H>
    for S
{
    fn arc_weak_get_service_with_host(this: &'s sync::Weak<Self>, _host: &'h H) -> sync::Weak<S> {
        this.clone()
    }
}
