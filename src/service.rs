use std::{
    any::{Any, TypeId},
    marker::PhantomData,
    mem::transmute_copy,
    ptr::NonNull,
    rc::Rc,
    sync::Arc,
};

use crate::ref_counter::{RcType, RefCounter};

pub trait Service: Any {}

#[repr(C)]
#[derive(Clone, Copy)]
union ServicePtr {
    /// This is not really a pointer to a dyn Service,
    /// but a pointer to another Service trait!
    fat: NonNull<dyn Service>,
    thin: NonNull<()>,
}
impl ServicePtr {
    fn new<S: Service + ?Sized>(ptr: NonNull<S>) -> Self {
        if size_of::<NonNull<S>>() == size_of::<NonNull<dyn Service>>() {
            Self {
                fat: unsafe { transmute_copy::<NonNull<S>, NonNull<dyn Service>>(&ptr) },
            }
        } else if size_of::<NonNull<S>>() == size_of::<NonNull<()>>() {
            Self {
                thin: unsafe { transmute_copy::<NonNull<S>, NonNull<()>>(&ptr) },
            }
        } else {
            unreachable!("NonNull pointer with unexpected size")
        }
    }
    /// Safety:
    /// Casting a thin pointer to a fat pointer causes undefined behaviour!
    unsafe fn cast<S: ?Sized>(self) -> NonNull<S> {
        if size_of::<NonNull<S>>() == size_of::<NonNull<dyn Service>>() {
            unsafe { transmute_copy::<NonNull<dyn Service>, NonNull<S>>(&self.fat) }
        } else if size_of::<NonNull<S>>() == size_of::<NonNull<()>>() {
            unsafe { transmute_copy::<NonNull<()>, NonNull<S>>(&self.thin) }
        } else {
            unreachable!("NonNull pointer with unexpected size")
        }
    }
}
pub struct DynServiceRef<'s> {
    service_trait_id: TypeId,
    ptr: ServicePtr,
    inner_size: usize,
    lifetime: PhantomData<&'s dyn Service>,
}
impl<'s> DynServiceRef<'s> {
    pub fn new<S: Service + ?Sized>(dyn_service: &'s S) -> Self {
        Self {
            service_trait_id: TypeId::of::<S>(),
            ptr: ServicePtr::new(NonNull::from(dyn_service)),
            inner_size: size_of_val(dyn_service),
            lifetime: PhantomData,
        }
    }
    pub fn cast_ref<S: Service + ?Sized>(&self) -> Option<&'s S> {
        if self.service_trait_id == TypeId::of::<S>() {
            Some(unsafe { self.ptr.cast().as_ref() })
        } else {
            None
        }
    }
}
impl DynServiceRef<'static> {
    pub(crate) unsafe fn into_rc(
        self,
        rc_type: RcType,
        reference_rc_ptr: NonNull<()>,
        reference_rc_inner_size: usize,
    ) -> Result<DynServiceRc, Self> {
        if unsafe { self.ptr.thin } == reference_rc_ptr
            && self.inner_size == reference_rc_inner_size
        {
            Ok(DynServiceRc {
                rc_type,
                service_trait_id: self.service_trait_id,
                ptr: self.ptr,
                phantom: PhantomData,
            })
        } else {
            Err(self)
        }
    }
}

pub struct DynServiceRc {
    rc_type: RcType,
    service_trait_id: TypeId,
    ptr: ServicePtr,
    phantom: PhantomData<(Rc<dyn Service>, Arc<dyn Service>)>,
}
impl DynServiceRc {
    pub fn new<RC: RefCounter<Inner: Service> + 'static>(dyn_service: RC) -> Self {
        assert_eq!(size_of::<&RC::Inner>(), size_of::<&dyn Service>());

        Self {
            rc_type: RC::RC_TYPE,
            service_trait_id: TypeId::of::<RC::Inner>(),
            ptr: ServicePtr::new(dyn_service.into_non_null()),
            phantom: PhantomData,
        }
    }
    pub fn cast<RC: RefCounter<Inner: Service> + 'static>(self) -> Result<RC, Self> {
        if self.service_trait_id == TypeId::of::<RC::Inner>() && self.rc_type == RC::RC_TYPE {
            Ok(unsafe { RC::from_non_null(self.ptr.cast()) })
        } else {
            Err(self)
        }
    }
}
