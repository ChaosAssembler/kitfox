#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
use crate::GetServiceWithHost;
use crate::{GetService, HasDefaultPreInit, NewWithHost, module::IntoWithHost};

#[cfg_attr(not(feature = "checked_type_aliases"), expect(type_alias_bounds))]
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
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S, P, M, H: ?Sized> GetServiceWithHost<'s, 'h, S, H> for OptInit<P, M>
where
    P: GetService<'s, S>,
    M: GetService<'s, S>,
{
    fn get_service_with_host(&'s self, _host: &'h H) -> S {
        self.get_service()
    }
}
