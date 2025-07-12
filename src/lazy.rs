use std::{cell::UnsafeCell, marker::PhantomData, mem::ManuallyDrop, sync::Once};

union Data<T, F> {
    value: ManuallyDrop<T>,
    f: ManuallyDrop<F>,
}

pub(crate) struct ParamLazyLock<T, I, F = for<'i> fn(&'i I) -> T> {
    once: Once,
    data: UnsafeCell<Data<T, F>>,
    phantom: PhantomData<I>,
}
impl<T, I, F> ParamLazyLock<T, I, F> {
    pub(crate) const fn new(f: F) -> Self {
        Self {
            once: Once::new(),
            data: UnsafeCell::new(Data {
                f: ManuallyDrop::new(f),
            }),
            phantom: PhantomData,
        }
    }
    pub(crate) fn new_init(value: T) -> Self {
        let once = Once::new();
        once.call_once(|| {});
        Self {
            once,
            data: UnsafeCell::new(Data {
                value: ManuallyDrop::new(value),
            }),
            phantom: PhantomData,
        }
    }
    pub(crate) fn get_or_init<'i>(&self, input: &'i I) -> &T
    where
        F: FnOnce(&'i I) -> T,
    {
        let data = self.data.get();
        self.once.call_once(|| unsafe {
            (*data).value = ManuallyDrop::new(ManuallyDrop::into_inner(data.read().f)(input))
        });
        unsafe { &(*data).value }
    }
}
