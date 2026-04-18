#![cfg(test)]

use std::{cell::Cell, rc::Rc, sync::Arc};

use instance_counter::InstanceCounter;
use kitfox::{PreArc, PreRc};
use proptest::proptest;

thread_local! {
    static INSTANCE_COUNT: Cell<usize> = const { Cell::new(0) };
}

mod instance_counter {
    use super::*;

    pub(super) struct InstanceCounter {
        _prv: u32, // Some space
    }
    impl InstanceCounter {
        pub(super) fn new() -> Self {
            INSTANCE_COUNT.set(INSTANCE_COUNT.get() + 1);
            Self { _prv: 0 }
        }
    }
    impl Drop for InstanceCounter {
        fn drop(&mut self) {
            INSTANCE_COUNT.set(INSTANCE_COUNT.get() - 1);
        }
    }
}

// NOTE: Weak::weak_count always returns 0, if strong_count is 0. So the actual weak value cannot be read.

#[test]
fn pre_rc_uninitialized() {
    let prc = PreRc::<InstanceCounter>::new();
    assert_eq!(prc.weak().strong_count(), 0);
    // Uninitialized data must be inaccessible
    assert!(prc.weak().upgrade().is_none());
}

#[test]
fn pre_arc_uninitialized() {
    let prc = PreArc::<InstanceCounter>::new();
    assert_eq!(prc.weak().strong_count(), 0);
    // Uninitialized data must be inaccessible
    assert!(prc.weak().upgrade().is_none());
}

proptest!(
    #[test]
    fn pre_rc_initialize(pre_weak_count: u8) {
        let pre_weak_count = pre_weak_count as usize;

        let prc = PreRc::<InstanceCounter>::new();
        let weaks = vec![prc.weak().clone(); pre_weak_count];
        assert_eq!(prc.weak().strong_count(), 0);

        let rc = prc.initialize(InstanceCounter::new());
        assert_eq!(Rc::strong_count(&rc), 1);
        assert_eq!(Rc::weak_count(&rc), pre_weak_count);
        for weak in &weaks {
            assert_eq!(weak.weak_count(), pre_weak_count)
        }

        drop(weaks);
    }

    #[test]
    fn pre_arc_initialize(pre_weak_count: u8) {
        let pre_weak_count = pre_weak_count as usize;

        let prc = PreArc::<InstanceCounter>::new();
        let weaks = vec![prc.weak().clone(); pre_weak_count];
        assert_eq!(prc.weak().strong_count(), 0);

        let rc = prc.initialize(InstanceCounter::new());
        assert_eq!(Arc::strong_count(&rc), 1);
        assert_eq!(Arc::weak_count(&rc), pre_weak_count);
        for weak in &weaks {
            assert_eq!(weak.weak_count(), pre_weak_count)
        }

        drop(weaks);
    }
);
