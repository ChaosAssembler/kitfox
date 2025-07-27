use std::{rc::Rc, sync::Arc};

pub trait GetService<'service, Service> {
    fn get_service(&'service self) -> Service;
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
