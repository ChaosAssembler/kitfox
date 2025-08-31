use std::cell::Cell;

use crate::{GetService, HasDefaultPreInit, NewWithHost, module::IntoWithHost};

pub type OptInitDefault<M: HasDefaultPreInit> = OptInit<M::DefaultPreInit, M>;

pub enum OptInit<P, M> {
    PreInit(P),
    Init(M),
}
impl<P, M> OptInit<P, M> {
    pub fn init(self) -> Option<M> {
        match self {
            Self::Init(init) => Some(init),
            _ => None,
        }
    }
    pub fn make_init<'h, Host: ?Sized>(self, host: &'h Host) -> Self
    where
        P: IntoWithHost<'h, M, Host>,
    {
        match self {
            Self::PreInit(preinit) => Self::Init(preinit.into_with_host(host)),
            init_m @ Self::Init(_) => init_m,
        }
    }
    pub fn unwrap_or_init<'h, Host: ?Sized>(self, host: &'h Host) -> M
    where
        P: IntoWithHost<'h, M, Host>,
    {
        match self {
            Self::PreInit(preinit) => preinit.into_with_host(host),
            Self::Init(init) => init,
        }
    }
}

impl<'h, P, M, Host: ?Sized> NewWithHost<'h, Host> for OptInit<P, M>
where
    P: NewWithHost<'h, Host>,
{
    fn new_with_host(host: &'h Host) -> Self {
        Self::PreInit(P::new_with_host(host))
    }
}

impl<'s, S, P, M> GetService<'s, S> for OptInit<P, M>
where
    P: GetService<'s, S>,
    M: GetService<'s, S>,
{
    fn get_service(&'s self) -> S {
        match self {
            Self::PreInit(preinit) => preinit.get_service(),
            Self::Init(module) => module.get_service(),
        }
    }
}
impl<'s, S, P, M> GetService<'s, S> for Cell<OptInit<P, M>>
where
    // S needs to be retrievable, no matter how small the lifetime 't is
    // 't can be thought of a the scope of get_service()
    for<'t> P: GetService<'t, S>,
    for<'t> M: GetService<'t, S>,
{
    fn get_service(&'s self) -> S {
        #[expect(clippy::needless_lifetimes)]
        unsafe fn as_ref_with_local_lifetime<'local, T>(ptr: &'local *mut T) -> &'local T {
            unsafe { &**ptr }
        }
        unsafe {
            // To keep the opt_init lifetime in this scope tied to this variable
            let cell_ptr = self.as_ptr();

            // get_service() cannot borrow from self with 's, since it must use the temporary lifetime
            // of cell_ptr
            as_ref_with_local_lifetime(&cell_ptr).get_service()
        }
    }
}
