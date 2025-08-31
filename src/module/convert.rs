pub trait IntoWithHost<'h, T, Host: ?Sized> {
    fn into_with_host(self, host: &'h Host) -> T;
}
impl<'h, T, U, Host: ?Sized> IntoWithHost<'h, U, Host> for T
where
    U: From<T>,
{
    fn into_with_host(self, _host: &'h Host) -> U {
        U::from(self)
    }
}
