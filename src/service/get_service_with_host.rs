use std::{cell::OnceCell, sync::OnceLock};

use crate::NewWithHost;

use super::GetService;

pub trait GetServiceWithHost<'service, 'host, Service, Host: ?Sized> {
    fn get_service_with_host(&'service self, host: &'host Host) -> Service;
}
impl<'s, 'h, S, H: ?Sized, M: ?Sized> GetServiceWithHost<'s, 'h, S, H> for M
where
    M: GetService<'s, S>,
{
    fn get_service_with_host(&'s self, _host: &'h H) -> S {
        self.get_service()
    }
}

impl<'s, S, M> !GetService<'s, S> for OnceCell<M> {}
impl<'s, 'h, S, H: ?Sized, M> GetServiceWithHost<'s, 'h, S, H> for OnceCell<M>
where
    M: GetServiceWithHost<'s, 'h, S, H> + NewWithHost<'h, H>,
{
    fn get_service_with_host(&'s self, host: &'h H) -> S {
        self.get_or_init(|| M::new_with_host(host))
            .get_service_with_host(host)
    }
}

impl<'s, S, M> !GetService<'s, S> for OnceLock<M> {}
impl<'s, 'h, S, H: ?Sized, M> GetServiceWithHost<'s, 'h, S, H> for OnceLock<M>
where
    M: GetServiceWithHost<'s, 'h, S, H> + NewWithHost<'h, H>,
{
    fn get_service_with_host(&'s self, host: &'h H) -> S {
        self.get_or_init(|| M::new_with_host(host))
            .get_service_with_host(host)
    }
}
