//! A device that says what it is told to say.

use ow_port_platform::{DevicePort, MAX_NOTE_BYTES, Vitals};
use std::sync::{Arc, Mutex, PoisonError};

/// A device whose state is set by whoever holds a copy of it: all copies are one device.
/// A new one says nothing of its memory or battery.
#[derive(Debug, Clone, Default)]
pub struct NullDevice(Arc<Mutex<(Vitals, String)>>);

impl NullDevice {
    /// A device that says nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets what it says from now on.
    pub fn set(&self, vitals: Vitals) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).0 = vitals;
    }

    /// The last note left with it.
    pub fn noted(&self) -> String {
        let held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.1.clone()
    }
}

impl DevicePort for NullDevice {
    fn vitals(&mut self) -> Vitals {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).0
    }

    fn note(&mut self, doing: &str) {
        let mut held = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        held.1 = doing.chars().take(MAX_NOTE_BYTES / 4).collect();
    }
}
