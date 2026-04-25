use std::{
    rc::{self, Rc},
    sync::{self, Arc},
};

pub use kitfox_derive::GetService;

pub trait GetService<'service, Service> {
    fn get_service(&'service self) -> Service;
}
pub trait GetServiceMut<'service, Service> {
    fn get_service_mut(&'service mut self) -> Service;
}

pub trait RcGetService<'service, Service> {
    fn rc_get_service(self: &'service Rc<Self>) -> Service;
}
impl<'s, M: ?Sized, S> RcGetService<'s, S> for M
where
    M: GetService<'s, S>,
{
    fn rc_get_service(self: &'s Rc<Self>) -> S {
        (**self).get_service()
    }
}
impl<'s, M: ?Sized, S> GetService<'s, S> for Rc<M>
where
    M: RcGetService<'s, S>,
{
    fn get_service(&'s self) -> S {
        self.rc_get_service()
    }
}

pub trait ArcGetService<'service, Service> {
    fn arc_get_service(self: &'service Arc<Self>) -> Service;
}
impl<'s, M: ?Sized, S> ArcGetService<'s, S> for M
where
    M: GetService<'s, S>,
{
    fn arc_get_service(self: &'s Arc<Self>) -> S {
        (**self).get_service()
    }
}
impl<'s, M: ?Sized, S> GetService<'s, S> for Arc<M>
where
    M: ArcGetService<'s, S>,
{
    fn get_service(&'s self) -> S {
        self.arc_get_service()
    }
}

pub trait RcWeakGetService<'service, Service> {
    fn rc_weak_get_service(this: &'service rc::Weak<Self>) -> Service;
}
impl<'s, M: ?Sized, S> GetService<'s, S> for rc::Weak<M>
where
    M: RcWeakGetService<'s, S>,
{
    fn get_service(&'s self) -> S {
        M::rc_weak_get_service(self)
    }
}

pub trait ArcWeakGetService<'service, Service> {
    fn arc_weak_get_service(this: &'service sync::Weak<Self>) -> Service;
}
impl<'s, M: ?Sized, S> GetService<'s, S> for sync::Weak<M>
where
    M: ArcWeakGetService<'s, S>,
{
    fn get_service(&'s self) -> S {
        M::arc_weak_get_service(self)
    }
}
