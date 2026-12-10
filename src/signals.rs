// Copyright (C) 2026 Jorge Andre Castro
// GPL-2.0-or-later

//! Single-consumer signals for sharing the latest IMU samples between tasks.
//!
//! The application must provide a `critical-section` implementation.

use crate::BmiData;
#[cfg(all(feature = "embassy", not(feature = "hasard")))]
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
#[cfg(feature = "hasard")]
use hasard_sync_backend::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};

/// Latest accelerometer sample.
#[cfg(any(feature = "hasard", feature = "embassy"))]
pub static ACCEL_SIGNAL: Signal<CriticalSectionRawMutex, BmiData> = Signal::new();

/// Latest gyroscope sample.
#[cfg(any(feature = "hasard", feature = "embassy"))]
pub static GYRO_SIGNAL: Signal<CriticalSectionRawMutex, BmiData> = Signal::new();
