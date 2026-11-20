# embassy-am2302 (v0.8.0) 🦅

[![Crates.io](https://img.shields.io/crates/v/embassy-am2302.svg)](https://crates.io/crates/embassy-am2302)
[![Documentation](https://docs.rs/embassy-am2302/badge.svg)](https://docs.rs/embassy-am2302)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

Async `no_std` driver for the AM2302 (DHT22) temperature and humidity sensor.

Designed for the Embassy ecosystem (embassy-time and embassy-sync), with support
for RP2350 RISC-V backends.

## ⚠️ Deprecated versions

**Versions 0.1.x, 0.2.x, 0.3.x and 0.4.x are deprecated and should no longer be used.**

These older versions suffer from:
- Inter-task `EnvData` structure conflicts
- Critical typing issues
- Signal system incompatibilities
- Unstable async behavior

---

## 📝 Changelog

See [CHANGELOG.md](CHANGELOG.md) for the history of changes, improvements and fixes.

----

## Features

- **Async API**: Uses Embassy time for the start signal; sensor pulses are read by polling.

- **RP2350 calibration**: Thresholds adapted to processor speed, including for Pico 2.

- **Inter-task decoupling**: Built-in signals module for thread-safe communication between tasks.

- **Zero allocation**: Suitable for bare-metal systems.

- **RISC-V support**: Optional Embassy backends for RP2350 Hazard3.

----

## Installation

```toml
[dependencies]
embassy-am2302 = "0.8.0"
embassy-time  = "0.5" 
embassy-sync  = "0.8" 
embedded-hal  = "1.0"  
```

The default features use the upstream Embassy time and sync backends. For
RP2350 RISC-V, disable the defaults and select the RISC-V backends instead:

```toml
[dependencies]
embassy-am2302 = { version = "0.8.0", default-features = false, features = ["time-riscv", "sync-riscv"] }
```

Select one time backend and one sync backend; do not enable an upstream
backend together with its RISC-V counterpart.
----

## Threshold constants (calibration)

The DHT22 encodes data using pulse durations. Processor speed and the execution
environment influence the loop count, so calibrate the threshold for your setup:

| Constant | Board | Frequency | Threshold |
|-----------|-------|-----------|-----------------|
| `PICO2_BIT_THRESHOLD` | Raspberry Pi Pico 2 | 150 MHz | 40 |
| `PICO_BIT_THRESHOLD` | Raspberry Pi Pico | 125 MHz | 33 |

**Note**: Longer cables may require a higher threshold.

---

## Complete example: LCD and sensor integration

The following example coordinates the sensor and an HD44780 LCD using Embassy tasks.

```rust
#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::gpio::{Flex, Pull};
use embassy_rp::i2c::{Config as I2cConfig, I2c};
use embassy_time::{Delay, Duration, Timer};
use hd44780_i2c_nostd::LcdI2c;
use core::fmt::Write;
use heapless::String;

// Use the driver and the global signal
use embassy_am2302::{am2302_read, EnvData};
use embassy_am2302::signals::ENV_SIGNAL;

#[embassy_executor::task]
async fn sensor_task(mut pin: Flex<'static>) {
    loop {
        // Example threshold; calibrate it for your setup
        match am2302_read(&mut pin, 120).await { 
            Ok(data) => ENV_SIGNAL.signal(data),
            Err(_)   => ENV_SIGNAL.signal(EnvData { temp: 999.0, hum: 0.0 }),
        }
        Timer::after(Duration::from_millis(2500)).await;
    }
}

#[embassy_executor::task]
async fn display_task(mut lcd: LcdI2c<I2c<'static, embassy_rp::peripherals::I2C0, embassy_rp::i2c::Async>>) {
    let mut delay = Delay;
    lcd.init(&mut delay).await.ok();
    lcd.set_backlight(true).ok();

    loop {
        let data = ENV_SIGNAL.wait().await; // Wait for a measurement from sensor_task
        let _ = lcd.clear(&mut delay).await;
        
        let mut s: String<16> = String::new();
        if data.temp > 500.0 {
            write!(lcd, "SENSOR ERROR").ok();
        } else {
            write!(s, "T: {:.1} C", data.temp).ok();
            lcd.set_cursor(0, 0, &mut delay).await.ok();
            lcd.write_str(s.as_str(), &mut delay).await.ok();
        }
    }
}
```
---

## Wiring (RP2350a example)

To avoid sensor errors (represented by 999.0 in the example), use the following wiring:

- **VCC**: 3.3V (recommended).
- **DATA**: GP22 (physical pin 29).
- **GND**: Common ground.
- **PULL-UP**: Add a physical 4.7kΩ resistor between DATA and 3.3V.

---

## Why this architecture?

The built-in `ENV_SIGNAL` decouples tasks:

- The reading task handles the sensor's critical timing.

- The display or logging task reacts when data becomes available.

- No risky global variables (`static mut`): data passes through a critical-section-protected signal.

----

## Build targets

RISC-V RP2350:

```sh
cargo check \
  --target riscv32imac-unknown-none-elf \
  --no-default-features \
  --features time-riscv,sync-riscv
```

ARM Cortex-M:

```sh
cargo check --target thumbv7em-none-eabihf
```

## 🛡️ License

Licensed under either:

  - MIT license (http://opensource.org/licenses/MIT)

  - Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

----

## Copyright

Copyright (C) 2026 Jorge Andre Castro