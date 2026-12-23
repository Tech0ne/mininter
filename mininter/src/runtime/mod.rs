pub mod intrinsics;
pub mod value;
pub mod vm;

pub use value::{FromValue, Function, IntoValue, NativeFunction, Value};
pub use vm::{ApiFunction, Vm};

use std::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Extension trait for `RwLock` that recovers from poisoning.
///
/// In a single-threaded VM, locks never get poisoned. If they somehow do
/// (e.g. a panic in a native function), the data is still valid — poisoning
/// is just a flag, not corruption. These helpers clear the poison and
/// return the guard, avoiding bare `.unwrap()` everywhere.
pub trait RwLockExt<T> {
    fn r(&self) -> RwLockReadGuard<'_, T>;
    fn w(&self) -> RwLockWriteGuard<'_, T>;
}

impl<T> RwLockExt<T> for RwLock<T> {
    fn r(&self) -> RwLockReadGuard<'_, T> {
        self.read().unwrap_or_else(|e| e.into_inner())
    }
    fn w(&self) -> RwLockWriteGuard<'_, T> {
        self.write().unwrap_or_else(|e| e.into_inner())
    }
}
