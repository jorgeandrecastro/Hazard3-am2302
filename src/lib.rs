// Copyright (C) 2026 Jorge Andre Castro

#![no_std]
#![forbid(unsafe_code)]

//! Async `no_std` driver for the AM2302 (DHT22) sensor.
//! Uses `embedded-hal` for GPIO pins and the selected time backend for delays.
//! Choose exactly one of these mutually exclusive configurations:
//!
//! - RISC-V: the default `riscv` feature uses `hazard3-time` and
//!   `hazard3-sync`.
//! - ARM: disable default features and select `arm`, which uses upstream
//!   `embassy-time` and `embassy-sync`.
//!
//! Do not enable a RISC-V feature together with an ARM feature.
//!
//! ## Threshold calibration
//!
//! The DHT22 encodes bits by the duration of the high signal:
//! ~28 µs → bit `0`, ~70 µs → bit `1`. This crate measures that duration
//! by **counting loop iterations**. The threshold depends on the MCU
//! frequency and execution environment. The constants below are calibrated
//! for these Raspberry Pi boards only; other targets need their own threshold:
//!
//! | Board                        | Frequency | Constant                |
//! |------------------------------|-----------|-------------------------|
//! | Raspberry Pi Pico 2 (RP2350) | 150 MHz   | [`PICO2_BIT_THRESHOLD`] |
//! | Raspberry Pi Pico (RP2040)   | 125 MHz   | [`PICO_BIT_THRESHOLD`]  |
//!
//! ## ARM example — Embassy configuration
//!
//! Build with `--no-default-features --features arm`.
//!
//! ```rust,ignore
//! use embassy_rp::gpio::Flex;
//! use hazard3_am2302::{am2302_read, PICO2_BIT_THRESHOLD};
//!
//! #[embassy_executor::task]
//! async fn sensor_task(mut pin: Flex<'static>) {
//!     loop {
//!         match am2302_read(&mut pin, PICO2_BIT_THRESHOLD).await {
//!             Ok(data) => defmt::info!("{}°C  {}%", data.temp, data.hum),
//!             Err(_)   => {}
//!         }
//!         embassy_time::Timer::after_secs(3).await;
//!     }
//! }
//! ```

// Backend configuration: never enable an RISC-V and an ARM feature together.

#[cfg(all(feature = "time-riscv", feature = "time-arm"))]
compile_error!("Features \"time-riscv\" and \"time-arm\" are mutually exclusive.");

#[cfg(all(feature = "sync-riscv", feature = "sync-arm"))]
compile_error!("Features \"sync-riscv\" and \"sync-arm\" are mutually exclusive.");

#[cfg(feature = "time-riscv")]
use hazard3_time::{Duration, Timer};

#[cfg(feature = "time-arm")]
use embassy_time::{Duration, Timer};

pub mod signals;

use embedded_hal::digital::{InputPin, OutputPin};

/// Threshold calibrated for the **Raspberry Pi Pico 2 (RP2350)** at 150 MHz.
pub const PICO2_BIT_THRESHOLD: u32 = 40;

/// Threshold calibrated for the **Raspberry Pi Pico (RP2040)** at 125 MHz.
pub const PICO_BIT_THRESHOLD: u32 = 33;

/// Environmental data read from the AM2302 sensor.
#[derive(Clone, Copy, Debug)]
pub struct EnvData {
    /// Temperature in °C. May be negative (DHT22 sign bit).
    pub temp: f32,
    /// Relative humidity in %, in the range `[0.0, 100.0]`.
    pub hum: f32,
}

/// Possible errors when reading the AM2302 sensor.
#[derive(Debug, PartialEq)]
pub enum Am2302Error<E> {
    /// Timeout during the handshake or bit reading.
    Timeout,
    /// Invalid checksum: corrupted data or incomplete transmission.
    ChecksumMismatch,
    /// Hardware error returned by the GPIO HAL.
    Gpio(E),
}

/// Reads a measurement from the AM2302 sensor.
///
/// # Arguments
///
/// * `pin` - GPIO pin implementing [`InputPin`] and [`OutputPin`]
///   (e.g. `embassy_rp::gpio::Flex`, `embassy_stm32::gpio::Flex`)
/// * `bit_threshold` - count threshold for distinguishing bit `0` from bit `1`
///
/// # Returns
///
/// `Ok(EnvData)` if the reading and checksum are valid,
/// `Err(Am2302Error)` otherwise.
pub async fn am2302_read<P, E>(pin: &mut P, bit_threshold: u32) -> Result<EnvData, Am2302Error<E>>
where
    P: InputPin<Error = E> + OutputPin<Error = E>,
{
    // 1. START SIGNAL: 20 ms low
    pin.set_low().map_err(Am2302Error::Gpio)?;
    Timer::after(Duration::from_millis(20)).await;
    pin.set_high().map_err(Am2302Error::Gpio)?;

    // 2. HANDSHAKE
    let mut timeout = 0u32;
    while pin.is_high().map_err(Am2302Error::Gpio)? {
        timeout += 1;
        if timeout > 10_000 {
            return Err(Am2302Error::Timeout);
        }
    }
    timeout = 0;
    while pin.is_low().map_err(Am2302Error::Gpio)? {
        timeout += 1;
        if timeout > 10_000 {
            return Err(Am2302Error::Timeout);
        }
    }
    timeout = 0;
    while pin.is_high().map_err(Am2302Error::Gpio)? {
        timeout += 1;
        if timeout > 10_000 {
            return Err(Am2302Error::Timeout);
        }
    }

    // 3. READ 40 BITS
    let mut data = [0u8; 5];

    for i in 0..40usize {
        timeout = 0;
        while pin.is_low().map_err(Am2302Error::Gpio)? {
            timeout += 1;
            if timeout > 10_000 {
                return Err(Am2302Error::Timeout);
            }
        }

        let mut high_count = 0u32;
        while pin.is_high().map_err(Am2302Error::Gpio)? {
            high_count += 1;
            if high_count > bit_threshold * 5 {
                break;
            }
        }

        if high_count > bit_threshold {
            data[i / 8] |= 1 << (7 - (i % 8));
        }
    }

    // 4. VALIDATE CHECKSUM
    let checksum = data[0]
        .wrapping_add(data[1])
        .wrapping_add(data[2])
        .wrapping_add(data[3]);

    if data[4] != checksum {
        return Err(Am2302Error::ChecksumMismatch);
    }

    // 5. DECODE
    let hum = (((data[0] as u16) << 8) | data[1] as u16) as f32 / 10.0;
    let mut temp = ((((data[2] & 0x7F) as u16) << 8) | data[3] as u16) as f32 / 10.0;
    if data[2] & 0x80 != 0 {
        temp = -temp;
    }

    Ok(EnvData { temp, hum })
}
