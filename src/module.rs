use std::{any::TypeId, ptr::NonNull, rc::Rc, sync::Arc};

use crate::{
    ref_counter::RefCounter,
    service::{DynServiceRc, DynServiceRef},
};

use super::host::Host;

pub use kitfox_derive::Module;

pub trait Module: AsService {
    fn new(host: &dyn Host) -> Self
    where
        Self: Sized;
}
impl<M: Module + Sized> Module for Rc<M> {
    fn new(host: &dyn Host) -> Self
    where
        Self: Sized,
    {
        Rc::new(M::new(host))
    }
}
impl<M: Module + Sized> Module for Arc<M> {
    fn new(host: &dyn Host) -> Self
    where
        Self: Sized,
    {
        Arc::new(M::new(host))
    }
}

pub trait AsService: 'static {
    fn as_service(&self, service_type_id: TypeId) -> Option<DynServiceRef>;
    fn as_rc_service(&self, service_trait_id: TypeId) -> Option<DynServiceRc> {
        let _ = service_trait_id;
        None
    }
}
impl<S: AsService + ?Sized> AsService for Rc<S> {
    fn as_service(&self, service_trait_id: TypeId) -> Option<DynServiceRef> {
        (**self).as_service(service_trait_id)
    }
    fn as_rc_service(&self, service_trait_id: TypeId) -> Option<DynServiceRc> {
        (**self).as_rc_service(service_trait_id).or_else(|| unsafe {
            let self_clone_ptr = Rc::into_raw(self.clone());
            (*self_clone_ptr)
                .as_service(service_trait_id)?
                .into_rc(
                    Self::RC_TYPE,
                    NonNull::new_unchecked(self_clone_ptr as *mut ()),
                    size_of_val(&*self_clone_ptr),
                )
                .ok()
        })
    }
}
impl<S: AsService + ?Sized> AsService for Arc<S> {
    fn as_service(&self, service_trait_id: TypeId) -> Option<DynServiceRef> {
        (**self).as_service(service_trait_id)
    }
    fn as_rc_service(&self, service_trait_id: TypeId) -> Option<DynServiceRc> {
        (**self).as_rc_service(service_trait_id).or_else(|| unsafe {
            let self_clone_ptr = Arc::into_raw(self.clone());
            (*self_clone_ptr)
                .as_service(service_trait_id)?
                .into_rc(
                    Self::RC_TYPE,
                    NonNull::new_unchecked(self_clone_ptr as *mut ()),
                    size_of_val(&*self_clone_ptr),
                )
                .ok()
        })
    }
}
