use std::any::TypeId;

use crate::{module::AsService, ref_counter::RefCounter, service::Service};

pub use dyn_host::DynHost;
pub use kitfox_derive::{Host, HostDefault};

mod dyn_host;

pub trait Host {
    fn get_module_dyn(&self, service_type_id: TypeId) -> Option<&dyn AsService>;
}

pub trait HostExt: Host {
    fn get_service<S: Service + ?Sized>(&self) -> Option<&S> {
        Some(
            self.get_module_dyn(TypeId::of::<S>())?
                .as_service(TypeId::of::<S>())?
                .cast_ref()
                .unwrap(),
        )
    }
    fn get_rc_service<RC: RefCounter<Inner: Service + ?Sized> + 'static>(&self) -> Option<RC> {
        Some(
            self.get_module_dyn(TypeId::of::<RC::Inner>())?
                .as_rc_service(TypeId::of::<RC::Inner>())?
                .cast()
                .ok()
                .unwrap(),
        )
    }
}
impl<H: Host + ?Sized> HostExt for H {}
