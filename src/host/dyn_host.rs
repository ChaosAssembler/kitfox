use std::{any::TypeId, collections::HashMap, rc::Rc, sync::Arc};

use crate::{
    host::Host,
    lazy::ParamLazyLock,
    module::{AsService, Module},
    ref_counter::RefCounter,
    service::Service,
};

pub struct DynHost<RcDynMod = Arc<dyn Module>>
where
    RcDynMod: RefCounter<Inner = dyn Module>,
{
    service_module_map: HashMap<TypeId, TypeId>,
    modules: HashMap<TypeId, ParamLazyLock<RcDynMod, Self>>,
}
impl<RcDynMod> Default for DynHost<RcDynMod>
where
    RcDynMod: RefCounter<Inner = dyn Module>,
{
    fn default() -> Self {
        Self {
            service_module_map: Default::default(),
            modules: Default::default(),
        }
    }
}
impl<RcDynMod> DynHost<RcDynMod>
where
    RcDynMod: RefCounter<Inner = dyn Module>,
{
    pub fn new() -> Self {
        Self::default()
    }
    pub fn register_service<M: Module, S: Service + ?Sized>(&mut self) {
        self.service_module_map
            .insert(TypeId::of::<S>(), TypeId::of::<M>());
    }
}

impl DynHost {
    pub fn add_module<M: Module>(&mut self) {
        self.modules.insert(
            TypeId::of::<M>(),
            ParamLazyLock::new_init(Arc::new(M::new(self))),
        );
    }
    pub fn add_module_deferred<M: Module>(&mut self) {
        self.modules.insert(
            TypeId::of::<M>(),
            ParamLazyLock::new(|host| Arc::new(M::new(host))),
        );
    }
}
impl DynHost<Rc<dyn Module>> {
    pub fn add_module<M: Module>(&mut self) {
        self.modules.insert(
            TypeId::of::<M>(),
            ParamLazyLock::new_init(Rc::new(M::new(self))),
        );
    }
    pub fn add_module_deferred<M: Module>(&mut self) {
        self.modules.insert(
            TypeId::of::<M>(),
            ParamLazyLock::new(|host| Rc::new(M::new(host))),
        );
    }
}

impl<RcDynMod> Host for DynHost<RcDynMod>
where
    RcDynMod: RefCounter<Inner = dyn Module> + AsService,
{
    fn get_module_dyn(&self, service_type_id: TypeId) -> Option<&dyn AsService> {
        Some(self.modules[self.service_module_map.get(&service_type_id)?].get_or_init(self))
    }
}
