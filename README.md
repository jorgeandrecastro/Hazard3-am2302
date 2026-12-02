# hazard3-am2302 (v0.9.0) 🦅

[![Crates.io](https://img.shields.io/crates/v/hazard3-am2302.svg)](https://crates.io/crates/hazard3-am2302)
[![Documentation](https://docs.rs/hazard3-am2302/badge.svg)](https://docs.rs/hazard3-am2302)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT%20or%20Apache--2.0-blue.svg)](https://opensource.org/licenses/MIT)

Async `no_std` driver for the AM2302 (DHT22) temperature and humidity sensor.

The crate provides two mutually exclusive target configurations:

- **RISC-V + Hazard3:** the default configuration, using
  `hazard3-time` and `hazard3-sync`.
- **ARM + Embassy:** an explicit configuration, using upstream `embassy-time`
  and `embassy-sync`.

Do not enable both configurations in the same build. The `riscv` and `arm`
features are alternatives, as are their individual `time-*` and `sync-*`
features.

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

- **Async API**: Uses the active configuration's timer for the start signal;
  sensor pulses are read by polling.

- **Configurable bit threshold**: Calibrate pulse detection for the target MCU
  and execution environment. The provided Pico constants are board-specific
  calibration values, not a limit on supported hardware.

- **Inter-task decoupling**: Built-in signals module for thread-safe communication between tasks.

- **Zero allocation**: Suitable for bare-metal systems.

- **RISC-V support**: Hazard3 async time and sync backends.

- **ARM support**: Embassy time and sync backends.

----

## Installation

For a RISC-V target using the Hazard3 async backend (the default):

```toml
[dependencies]
hazard3-am2302 = "0.9"
```

For an ARM target using Embassy:

```toml
[dependencies]
hazard3-am2302 = { version = "0.9", default-features = false, features = ["arm"] }
```

The `riscv` feature is the complete RISC-V configuration:

- `riscv` = `time-riscv` + `sync-riscv`

The `arm` feature is the complete ARM configuration:

- `arm` = `time-arm` + `sync-arm`

Never combine `riscv` or `time-riscv` or `sync-riscv` with `arm`,
`time-arm`, or `sync-arm`.
----

## Threshold constants (calibration)

The DHT22 encodes data using pulse durations. Processor speed and the execution
environment influence the loop count, so calibrate the threshold for your setup:

| Constant | Calibration board | Frequency | Threshold |
|-----------|-------------------|-----------|-----------|
| `PICO2_BIT_THRESHOLD` | Raspberry Pi Pico 2 (RP2350) | 150 MHz | 40 |
| `PICO_BIT_THRESHOLD` | Raspberry Pi Pico (RP2040) | 125 MHz | 33 |

These constants are starting points for those boards only. Other MCUs and
execution environments need a threshold calibrated for their own timing.
Longer cables may also require a higher threshold.


---

## Wiring (RP2350 example)

This is one wiring example for an RP2350 board; it is not a hardware
requirement for the driver:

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

RISC-V with the Hazard3 async backend:

```sh
cargo check \
  --target riscv32imac-unknown-none-elf \
  --no-default-features \
  --features riscv
```

ARM Cortex-M with Embassy:

```sh
cargo check \
  --target thumbv7em-none-eabihf \
  --no-default-features \
  --features arm
```

## 🛡️ License

Licensed under either:

  - MIT license (http://opensource.org/licenses/MIT)

  - Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0)

----

## Copyright

Copyright (C) 2026 Jorge Andre Castro