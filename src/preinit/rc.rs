#[cfg(feature = "layout_for_ptr")]
use std::mem::align_of_val_raw;
#[cfg(all(feature = "ptr_alignment_type", not(feature = "alloc_layout_extra")))]
use std::ptr::Alignment;
use std::{
    alloc::Layout,
    cell::Cell,
    mem::{ManuallyDrop, MaybeUninit},
    rc::{Rc, Weak},
};

#[cfg(not(all(feature = "negative_impls", feature = "with_negative_coherence")))]
use crate::GetServiceWithHost;
use crate::{GetService, IntoWithHost, NewWithHost};

use super::HasDefaultPreInit;

#[cfg(not(feature = "layout_for_ptr"))]
const unsafe fn align_of_val_raw<T>(val: *const T) -> usize
where
    T: ?Sized,
{
    unsafe { align_of_val(&*val) }
}

#[cfg(not(any(feature = "ptr_alignment_type", feature = "alloc_layout_extra")))]
struct Alignment(usize);
#[cfg(not(any(feature = "ptr_alignment_type", feature = "alloc_layout_extra")))]
impl Alignment {
    fn new(align: usize) -> Option<Self> {
        if align.is_power_of_two() {
            Some(Alignment(align))
        } else {
            None
        }
    }
    fn as_usize(&self) -> usize {
        self.0
    }
}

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
        let this = ManuallyDrop::new(self);
        let raw = Weak::as_ptr(&this.weak);
        let raw_uninit = raw as *const MaybeUninit<T>;

        #[cfg_attr(not(feature = "get_mut_unchecked"), expect(unused_mut))]
        let mut uninit_rc = unsafe { Rc::from_raw(raw_uninit) };

        unsafe {
            #[cfg(feature = "get_mut_unchecked")]
            Rc::get_mut_unchecked(&mut uninit_rc).write(value);
            #[cfg(not(feature = "get_mut_unchecked"))]
            (Rc::as_ptr(&uninit_rc) as *mut T).write(value);

            // `Rc::clone()` does not work for `strong_count == 0`
            this.strong_count().update(|cnt| cnt + 1);

            uninit_rc.assume_init()
        }
    }

    unsafe fn strong_count(&self) -> &Cell<usize> {
        #[repr(C)]
        struct RcInnerHeader {
            strong: Cell<usize>,
            weak: Cell<usize>,
        }

        let raw = Weak::as_ptr(&self.weak);

        let align = unsafe { align_of_val_raw(raw) };

        let layout = Layout::new::<RcInnerHeader>();

        #[cfg(feature = "alloc_layout_extra")]
        let padding = layout.padding_needed_for(align);
        #[cfg(not(feature = "alloc_layout_extra"))]
        let padding = {
            if let Some(align) = Alignment::new(align) {
                let align_m1 = align.as_usize() - 1;
                let len_rounded_up = (layout.size() + align_m1) & !align_m1;
                len_rounded_up - layout.size()
            } else {
                usize::MAX
            }
        };

        let offset = layout.size() + padding;

        unsafe {
            let inner = raw.byte_sub(offset) as *mut RcInnerHeader;
            &(*inner).strong
        }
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
