// Copyright (C) 2026 Jorge Andre Castro

//! Global signal carrying the latest measurement published by [`crate::am2302_read`].
//! The sync backend is selected with the crate's `riscv` or `arm` feature;
//! see the crate-level documentation for target setup.
//!
//! ## Usage
//!
//! [`ENV_SIGNAL`] is a last-value channel: only the latest measurement is
//! retained. If no one consumes the data between readings, the previous
//! value is overwritten.
//!
//! ```rust,ignore
//! use hazard3_am2302::signals::ENV_SIGNAL;
//!
//! #[embassy_executor::task]
//! async fn display_env() {
//!     loop {
//!         let data = ENV_SIGNAL.wait().await;
//!         defmt::info!("Temp: {}°C  Humidity: {}%", data.temp, data.hum);
//!     }
//! }
//! ```

#[cfg(feature = "sync-riscv")]
use hazard3_sync as selected_sync;

#[cfg(feature = "sync-arm")]
use embassy_sync as selected_sync;

use crate::EnvData;
use selected_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};

/// Global signal carrying the latest measurement published by [`crate::am2302_read`].
///
/// Uses a critical-section mutex (`CriticalSectionRawMutex`), compatible with
/// environments without an OS (bare-metal, `no_std`).
///
/// # Behavior
///
/// - `signal()` — publishes a new measurement (overwrites the previous unread value)
/// - `wait()` — asynchronously waits for the next available measurement
pub static ENV_SIGNAL: Signal<CriticalSectionRawMutex, EnvData> = Signal::new();
