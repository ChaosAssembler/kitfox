pub trait NewWithHost<'h, Host: ?Sized> {
    fn new_with_host(host: &'h Host) -> Self;
}
impl<'h, Host: ?Sized, T: Default> NewWithHost<'h, Host> for T {
    fn new_with_host(_host: &'h Host) -> Self {
        Self::default()
    }
}

pub trait InitWithHost<Host: ?Sized> {
    fn init_with_host(&self, host: &Host);
}
