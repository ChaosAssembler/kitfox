use std::{
    mem::{ManuallyDrop, MaybeUninit},
    sync::{
        Arc, Weak,
        atomic::{Ordering::Release, fence},
    },
};

#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
use crate::GetServiceWithHost;
use crate::{GetService, IntoWithHost, NewWithHost};

use super::HasDefaultPreInit;

pub struct PreArc<T> {
    weak: Weak<T>,
}
impl<T> Default for PreArc<T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T> PreArc<T> {
    pub fn new() -> Self {
        let weak_raw = Weak::into_raw(Arc::downgrade(&Arc::new_uninit()));
        Self {
            weak: unsafe { Weak::from_raw((*weak_raw).as_ptr()) },
        }
    }
    pub fn weak(&self) -> &Weak<T> {
        &self.weak
    }
    pub fn initialize(self, value: T) -> Arc<T> {
        // This forgets the weak
        let raw = Weak::into_raw(self.weak);
        let raw_uninit = raw as *const MaybeUninit<T>;

        #[cfg_attr(not(feature = "get_mut_unchecked"), expect(unused_mut))]
        let mut phantom_uninit_arc = ManuallyDrop::new(unsafe { Arc::from_raw(raw_uninit) });

        unsafe {
            #[cfg(feature = "get_mut_unchecked")]
            Arc::get_mut_unchecked(&mut phantom_uninit_arc).write(value);
            #[cfg(not(feature = "get_mut_unchecked"))]
            (Arc::as_ptr(&phantom_uninit_arc) as *mut T).write(value);
        }
        fence(Release);
        let uninit_arc = (*phantom_uninit_arc).clone();

        unsafe { uninit_arc.assume_init() }
    }
}

impl<'s, S, T> GetService<'s, S> for PreArc<T>
where
    Weak<T>: GetService<'s, S>,
{
    fn get_service(&'s self) -> S {
        self.weak.get_service()
    }
}
#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
impl<'s, 'h, S, H: ?Sized, T> GetServiceWithHost<'s, 'h, S, H> for PreArc<T>
where
    Weak<T>: GetService<'s, S>,
{
    fn get_service_with_host(&'s self, _host: &'h H) -> S {
        self.weak.get_service()
    }
}

impl<'h, Host, T> NewWithHost<'h, Host> for PreArc<T> {
    fn new_with_host(_host: &'h Host) -> Self {
        Self::new()
    }
}

impl<T> HasDefaultPreInit for Arc<T> {
    type DefaultPreInit = PreArc<T>;
}
impl<'h, T, Host> IntoWithHost<'h, Arc<T>, Host> for PreArc<T>
where
    T: NewWithHost<'h, Host>,
{
    fn into_with_host(self, host: &'h Host) -> Arc<T> {
        self.initialize(T::new_with_host(host))
    }
}
