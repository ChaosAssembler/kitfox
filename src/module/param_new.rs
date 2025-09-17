pub trait ParamNewWithHost<'h, P, Host: ?Sized> {
    fn param_new_with_host(param: P, host: &'h Host) -> Self;
}
