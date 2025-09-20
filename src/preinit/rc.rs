use std::{
    mem::{ManuallyDrop, MaybeUninit},
    rc::{Rc, Weak},
};

#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
use crate::GetServiceWithHost;
use crate::{GetService, IntoWithHost, NewWithHost};

use super::HasDefaultPreInit;

pub struct PreRc<T> {
    weak: Weak<T>,
}
impl<T> Default for PreRc<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> PreRc<T> {
    pub fn new() -> Self {
        let weak_raw = Weak::into_raw(Rc::downgrade(&Rc::new_uninit()));
        Self {
            weak: unsafe { Weak::from_raw((*weak_raw).as_ptr()) },
        }
    }
    pub fn weak(&self) -> &Weak<T> {
        &self.weak
    }
    pub fn initialize(self, value: T) -> Rc<T> {
        // This forgets the weak
        let raw = Weak::into_raw(self.weak);
        let raw_uninit = raw as *const MaybeUninit<T>;

        #[cfg_attr(not(feature = "get_mut_unchecked"), expect(unused_mut))]
        let mut phantom_uninit_rc = ManuallyDrop::new(unsafe { Rc::from_raw(raw_uninit) });

        unsafe {
            #[cfg(feature = "get_mut_unchecked")]
            Rc::get_mut_unchecked(&mut phantom_uninit_rc).write(value);
            #[cfg(not(feature = "get_mut_unchecked"))]
            (Rc::as_ptr(&phantom_uninit_rc) as *mut T).write(value);
        }
        let uninit_rc = (*phantom_uninit_rc).clone();

        unsafe { uninit_rc.assume_init() }
    }
}

impl<'s, S, T> GetService<'s, S> for PreRc<T>
where
    Weak<T>: GetService<'s, S>,
{
    fn get_service(&'s self) -> S {
        self.weak.get_service()
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S, H: ?Sized, T> GetServiceWithHost<'s, 'h, S, H> for PreRc<T>
where
    Weak<T>: GetService<'s, S>,
{
    fn get_service_with_host(&'s self, _host: &'h H) -> S {
        self.weak.get_service()
    }
}

impl<'h, Host, T> NewWithHost<'h, Host> for PreRc<T> {
    fn new_with_host(_host: &'h Host) -> Self {
        Self::new()
    }
}

impl<T> HasDefaultPreInit for Rc<T> {
    type DefaultPreInit = PreRc<T>;
}
impl<'h, T, Host> IntoWithHost<'h, Rc<T>, Host> for PreRc<T>
where
    T: NewWithHost<'h, Host>,
{
    fn into_with_host(self, host: &'h Host) -> Rc<T> {
        self.initialize(T::new_with_host(host))
    }
}
