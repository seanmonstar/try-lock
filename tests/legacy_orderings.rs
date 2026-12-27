#![allow(deprecated)]

extern crate try_lock;

use std::panic::{self, AssertUnwindSafe};
use std::sync::atomic::Ordering;

use try_lock::TryLock;

#[test]
fn legacy_strong_orderings_preserve_exclusion_and_release() {
    let lock = TryLock::new(0u8);
    for &acquire in &[Ordering::Acquire, Ordering::AcqRel, Ordering::SeqCst] {
        for &release in &[Ordering::Release, Ordering::SeqCst] {
            let mut guard = lock.try_lock_order(acquire, release).unwrap();
            *guard += 1;
            assert!(lock.try_lock().is_none());
            drop(guard);
            assert!(lock.try_lock().is_some());
        }
    }
    assert_eq!(lock.into_inner(), 6);
}

fn assert_rejected_without_acquiring(acquire: Ordering, release: Ordering) {
    let lock = TryLock::new(17u8);
    let rejected = panic::catch_unwind(AssertUnwindSafe(|| {
        let _guard = lock.try_lock_order(acquire, release);
    }));
    assert!(rejected.is_err(), "unsupported orderings were accepted");
    assert!(
        lock.try_lock().is_some(),
        "rejection left the lock acquired"
    );
}

#[test]
fn legacy_weak_acquire_orderings_are_rejected_before_acquiring() {
    for &acquire in &[Ordering::Relaxed, Ordering::Release] {
        for &release in &[Ordering::Release, Ordering::SeqCst] {
            assert_rejected_without_acquiring(acquire, release);
        }
    }
}

#[test]
fn legacy_weak_or_invalid_release_orderings_are_rejected_before_acquiring() {
    for &acquire in &[Ordering::Acquire, Ordering::AcqRel, Ordering::SeqCst] {
        for &release in &[Ordering::Relaxed, Ordering::Acquire, Ordering::AcqRel] {
            assert_rejected_without_acquiring(acquire, release);
        }
    }
}
