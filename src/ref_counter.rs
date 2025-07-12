use std::{ops::Deref, ptr::NonNull, rc::Rc, sync::Arc};

use crate::sealed::Sealed;

#[derive(PartialEq, Eq, Debug, Clone, Copy)]
pub enum RcType {
    Rc,
    Arc,
}

pub trait RefCounter: Sealed + Deref<Target = Self::Inner> {
    const RC_TYPE: RcType;
    type Inner: ?Sized;
    fn into_non_null(self) -> NonNull<Self::Inner>;
    /// # Safety
    /// Similar to `Arc::from_raw` and `Rc::from_raw`
    unsafe fn from_non_null(ptr: NonNull<Self::Inner>) -> Self;
}

impl<T: ?Sized> Sealed for Arc<T> {}
impl<T: ?Sized> RefCounter for Arc<T> {
    const RC_TYPE: RcType = RcType::Arc;
    type Inner = T;
    fn into_non_null(self) -> NonNull<Self::Inner> {
        NonNull::new(Self::into_raw(self) as *mut Self::Inner).unwrap()
    }
    unsafe fn from_non_null(ptr: NonNull<Self::Inner>) -> Self {
        unsafe { Self::from_raw(ptr.as_ptr() as *const Self::Inner) }
    }
}

impl<T: ?Sized> Sealed for Rc<T> {}
impl<T: ?Sized> RefCounter for Rc<T> {
    const RC_TYPE: RcType = RcType::Rc;
    type Inner = T;
    fn into_non_null(self) -> NonNull<Self::Inner> {
        NonNull::new(Self::into_raw(self) as *mut Self::Inner).unwrap()
    }
    unsafe fn from_non_null(ptr: NonNull<Self::Inner>) -> Self {
        unsafe { Self::from_raw(ptr.as_ptr() as *const Self::Inner) }
    }
}
