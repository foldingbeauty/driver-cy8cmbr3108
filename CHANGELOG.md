# Changelog

All notable changes to this project are documented in this file.

## [0.2.0] - 2026-12-30

### Changed

- `CY8CMBR3108::init` is now async and checks readiness through `ready`.
- `write_configuration` returns the result of `wake_up` instead of always reporting success.
- I2C errors are propagated from all register reads and configuration writes.
- `read_configuration_2_bytes` decodes two-byte registers as little-endian with `u16::from_le_bytes`.
- Configuration CRC bytes are written with `to_le_bytes` instead of byte casts.
- Documented all public items and enabled `missing_docs` warnings.
- Unified the crate root documentation with `README.md`.

### Fixed

- Removed an `unwrap` from `get_family_id`.
- Removed swallowed I2C errors in `read_all`, `write_all`, and `update_configuration`.
- Fixed the `CY8CMBR3XXX_SENSOR_EN` register value formatting.
- Corrected the reported I2C address in the `new` documentation.
- Fixed the crate name and stale content in `README.md`.
- Normalized the repository URL and keywords for crates.io.

## [0.1.0]

- Initial release.
