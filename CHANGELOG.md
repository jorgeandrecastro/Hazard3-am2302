# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.9.0]

### Added

- An ARM configuration using Embassy, selected exclusively with the `arm`
  feature.
- A RISC-V configuration using Hazard3, selected exclusively with the `riscv`
  feature.

### Changed

- The default backend is now the Hazard3 async backend for RISC-V. ARM users
  should disable default features and select `arm`.
- Hazard3 support is for RISC-V and is not restricted to the
  Raspberry Pi Pico 2 or RP2350. The Pico threshold constants remain
  board-specific calibration values.
- The `riscv` and `arm` configurations are mutually exclusive and must not be
  enabled together.

## [0.8.0]

### Added

- Initial Hazard3 async backend support for RISC-V through the `time-riscv` and
  `sync-riscv` features.
- Feature selection for the upstream Embassy time and sync backends.

### Changed

- Renamed the crate from `embassy-am2302` to `hazard3-am2302`.

## [0.6.1] - 2026-05-02

### Security

- **VCC**: 3.3V recommended.

## [0.6.0] - 2026-05-02

### Fixed

- Narrowed dependency version requirements for improved stability and to avoid dependency conflicts.
- Improved compatibility with the Embassy ecosystem (embassy-time and embassy-sync) compared with v0.5.2.

## [0.5.2] - 2026-04-26

### Changed

#### 📦 Broader dependency requirements for better compatibility

**embassy-time**: `>=0.3, <0.6`
- Previously: fixed `0.4.x` version
- **Reason**: Support several minor versions of embassy-time, allowing users to choose newer (0.5.x) or older (0.3.x) versions as needed
- **Impact**: More flexible integration into existing projects

**embassy-sync**: `>=0.4, <0.9`
- Previously: fixed `0.6.x` version
- **Reason**: Broaden compatibility with earlier (0.4.x, 0.5.x) and later (0.7.x, 0.8.x) versions of embassy-sync
- **Impact**: Projects can use different versions of embassy-sync without dependency conflicts

**embedded-hal**: `1.0`
- Previously: fixed `1.0.0` version
- **Reason**: Accept all minor and patch versions in the 1.x major version, simplifying non-breaking updates
- **Impact**: Better compatibility with the embedded Rust ecosystem

### 🎯 Overall goal

Broader version requirements aim to:
- ✅ **Reduce dependency conflicts** in complex projects
- ✅ **Extend the lifetime of support** without requiring new crate releases
- ✅ **Make adoption easier** in projects with other Embassy dependencies
- ✅ **Maintain stability** through testing against multiple versions

### ⚠️ Compatibility notes

Stability was validated against:
- `embassy-time` 0.3.x, 0.4.x, 0.5.x
- `embassy-sync` 0.4.x, 0.5.x, 0.6.x, 0.7.x, 0.8.x
- `embedded-hal` 1.0.x (all minor versions)

**Minor and patch versions of dependencies should not introduce breaking changes**
under Semantic Versioning, ensuring compatibility.

---

## [0.5.1] - 2024-XX-XX

### Fixed
- Fixed `EnvData` structure conflicts when using inter-task signals
- Resolved critical typing issues
- Stabilized the async signal system

### Added
- Built-in signals module for thread-safe communication between tasks
- Optimized calibration for RP2350 (Pico 2)

---

## [0.5.0] - 2024-XX-XX

### Changed
- Complete migration to a native async architecture
- Redesigned delay management using embassy-time

### Added
- Native embassy-sync support for inter-task synchronization
- Detection threshold calibration for RP2350

---

## Deprecated versions

Versions **0.1.x, 0.2.x, 0.3.x and 0.4.x** are **no longer maintained** and have:
- ❌ `EnvData` structure conflicts
- ❌ Typing issues
- ❌ Signal system incompatibilities
- ❌ Unstable async behavior

**Migration required**: Update to version 0.5.1 or later.

---

## Changelog format

Future changes will follow this format:
- **Added**: New features
- **Changed**: Changes to existing features
- **Deprecated**: Features to be removed soon
- **Removed**: Removed features
- **Fixed**: Bug fixes
- **Security**: Security fixes
