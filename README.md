```text
 ⡎⠑⢇⢸⢎⡱⡎⠑⡷⢾⣏⡱⣏⡱⢉⡹⢺ ⣎⣵⢎⡱ ⡏⢱⣏⡱⡇⡇⢸⣏⡉⣏⡱
 ⠣⠔ ⠇⠣⠜⠣⠔⠇⠸⠧⠜⠇⠱⠤⠜⠼⠄⠫⠜⠣⠜ ⠧⠜⠇⠱⠇⠸⠃⠧⠤⠇⠱
 Embedded HAL I2C driver for the CY8CMBR3108 Touch Controller
```

# CY8CMBR3108 Touch Controller Driver

Async `no_std` I2C driver for the [CY8CMBR3108 CapSense® Controller](docs/infineon-cy8cmbr3002-cy8cmbr3102-cy8cmbr3106s-cy8cmbr3108-cy8cmbr3110-cy8cmbr3116-datasheet-en.pdf).

The crate uses `embedded-hal` 1.0 and `embedded-hal-async` 1.0. It covers configuration writes, CRC calculation, reset and wake-up, and reads from the status and identification registers.

> [!CAUTION]
> This project is actively being developed with frequent breaking changes. APIs may shift, features are incomplete, and stability is not guaranteed. Use at your own risk and expect regular updates that might require code adjustments. Have fun!

> [!IMPORTANT]
> **Hi Squeaky Things** can happen at any time. This driver let the [_Little Weirdo_](https://github.com/hi-squeaky-things/little-weirdo) squeak, squuuueak, squeeeeeaak, squeaaaaaaaaak!

## Installation

Add the crate to your `Cargo.toml`:

```toml
[dependencies]
driver_cy8cmbr3108 = "0.2.0"
```

## Features

- Device readiness check and wake-up with retries
- Family ID, device ID, and revision reads
- 128-byte configuration write with CRC-16/CCITT-FALSE calculation
- Reset command after configuration
- Button status and proximity status reads
- Full configuration register block read

## Examples

The `examples` folder contains:

1. `touch_test.rs` - initializes the controller, writes the configuration, and prints button and proximity status
2. `scan_i2c.rs` - scans the I2C bus for connected devices

## API notes

- The default I2C address is `0x37` (`CY8CMBR3108_I2C_ADDR`).
- `write_configuration` writes `DEFAULT_CONFIG` and replaces its final two bytes with the calculated CRC.
- Two-byte register reads are decoded as little-endian.

## Changelog

See [CHANGELOG.md](CHANGELOG.md).

## Credits

- Inspired by various embedded touch controller drivers
- [Small Braille ASCII Font](https://patorjk.com/software/taag/#p=display&f=Small+Braille&t=LITTLE+WEIRDO&x=rainbow1&v=1&h=1&w=80&we=false)

## License

MIT
