#![no_std]
#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

use crc16::{State, CCITT_FALSE};
use embedded_hal::delay::DelayNs;
use registers::{
    CY8CMBR3XXX_BUTTON_STAT, CY8CMBR3XXX_CTRL_CMD, CY8CMBR3XXX_DEVICE_ID, CY8CMBR3XXX_DEVICE_REV,
    CY8CMBR3XXX_FAMILY_ID, CY8CMBR3XXX_PROX_STAT,
};

/// Async I2C driver for the CY8CMBR3108 capacitive touch controller.
#[derive(Debug)]
pub struct CY8CMBR3108<I2C, D> {
    i2c: I2C,
    address: u8,
    delay: D,
}

/// Default 7-bit I2C address of the CY8CMBR3108.
pub const CY8CMBR3108_I2C_ADDR: u8 = 0x37;

/// Family ID expected from a CY8CMBR3108.
pub const CY8CMBR3108_FAMILY_ID: u8 = 0x9A;

/// Size of the configuration register block in bytes.
pub const CY8CMBR3108_CONFIG_SIZE: usize = 128;

/// Control command that recalculates the configuration CRC.
pub const CY8CMBR3XXX_CTRL_CMD_CALC_CRC: u8 = 0x02;

/// Control command that resets the device.
pub const CY8CMBR3XXX_CTRL_CMD_RESET: u8 = 0xFF;

/// Register addresses used by the CY8CMBR3xxx family.
pub mod registers {
    /// Sensor enable register.
    pub const CY8CMBR3XXX_SENSOR_EN: u8 = 0x0F;
    /// Family ID register.
    pub const CY8CMBR3XXX_FAMILY_ID: u8 = 0x8F;
    /// Device ID register, two bytes wide.
    pub const CY8CMBR3XXX_DEVICE_ID: u8 = 0x90;
    /// Device revision register, two bytes wide.
    pub const CY8CMBR3XXX_DEVICE_REV: u8 = 0x92;
    /// Button status register, two bytes wide.
    pub const CY8CMBR3XXX_BUTTON_STAT: u8 = 0xAA;
    /// Proximity status register, two bytes wide.
    pub const CY8CMBR3XXX_PROX_STAT: u8 = 0xAE;
    /// Control command register.
    pub const CY8CMBR3XXX_CTRL_CMD: u8 = 0x86;
    /// Control command status register.
    pub const CY8CMBR3XXX_CTRL_CMD_STATUS: u8 = 0x88;
    /// Control command error register.
    pub const CY8CMBR3XXX_CTRL_CMD_ERR: u8 = 0x89;
}

/// Default configuration written by [`CY8CMBR3108::write_configuration`].
///
/// The last two bytes hold the CRC and are recalculated before writing.
pub const DEFAULT_CONFIG: [u8; CY8CMBR3108_CONFIG_SIZE] = [
    0xFF, 0x00, 0xFF, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x55, 0x55, 0x00, 0x00, 0x80, 0x80, 0x80, 0x80,
    0x80, 0x80, 0x80, 0x80, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x04, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x80,
    0x05, 0x00, 0x00, 0x02, 0x00, 0x02, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x1E, 0x1E, 0x00,
    0x00, 0x1E, 0x1E, 0x00, 0x00, 0x00, 0x01, 0x01,
    0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x10, 0x03, 0x01, 0x58,
    0x00, 0x37, 0x06, 0x00, 0x00, 0x0A, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x11, 0x9C,
];

impl<I2C: embedded_hal_async::i2c::I2c, D: DelayNs> CY8CMBR3108<I2C, D> {
    /// Creates a driver using the default I2C address of `0x37`.
    #[must_use]
    pub fn new(i2c: I2C, delay: D) -> Self {
        CY8CMBR3108 {
            i2c,
            address: CY8CMBR3108_I2C_ADDR,
            delay,
        }
    }

    /// Checks whether the device answers with the expected family ID.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn init(&mut self) -> Result<bool, I2C::Error> {
        self.ready().await
    }

    /// Checks whether the device is ready by reading its family ID.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn ready(&mut self) -> Result<bool, I2C::Error> {
        for _ in 0..2 {
            if let Ok(family_id) = self.get_family_id().await {
                if family_id == CY8CMBR3108_FAMILY_ID {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Writes [`DEFAULT_CONFIG`], updates its CRC, resets the device, and wakes it up.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn write_configuration(&mut self) -> Result<bool, I2C::Error> {
        let mut state = State::<CCITT_FALSE>::new();
        state.update(&DEFAULT_CONFIG[..CY8CMBR3108_CONFIG_SIZE - 2]);

        let mut config = DEFAULT_CONFIG;
        let crc = state.get().to_le_bytes();
        config[CY8CMBR3108_CONFIG_SIZE - 2..].copy_from_slice(&crc);

        self.write_all(0x00, &config).await?;
        self.update_configuration(CY8CMBR3XXX_CTRL_CMD, CY8CMBR3XXX_CTRL_CMD_CALC_CRC)
            .await?;

        self.delay.delay_ms(500);

        self.update_configuration(CY8CMBR3XXX_CTRL_CMD, CY8CMBR3XXX_CTRL_CMD_RESET)
            .await?;

        self.delay.delay_ms(100);

        self.wake_up().await
    }

    /// Polls the device until it responds or the retry limit is reached.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn wake_up(&mut self) -> Result<bool, I2C::Error> {
        for _ in 0..5 {
            if matches!(self.ready().await, Ok(true)) {
                return Ok(true);
            }
            self.delay.delay_ms(10);
        }
        Ok(false)
    }

    /// Reads the device family ID.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn get_family_id(&mut self) -> Result<u8, I2C::Error> {
        self.read_configuration_1_byte(CY8CMBR3XXX_FAMILY_ID).await
    }

    /// Reads the 16-bit device ID.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn get_device_id(&mut self) -> Result<u16, I2C::Error> {
        self.read_configuration_2_bytes(CY8CMBR3XXX_DEVICE_ID).await
    }

    /// Reads the 16-bit device revision.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn get_device_revision(&mut self) -> Result<u16, I2C::Error> {
        self.read_configuration_2_bytes(CY8CMBR3XXX_DEVICE_REV).await
    }

    /// Reads the 16-bit button status register.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn get_button_status(&mut self) -> Result<u16, I2C::Error> {
        self.read_configuration_2_bytes(CY8CMBR3XXX_BUTTON_STAT).await
    }

    /// Reads the 16-bit proximity status register.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn get_prox_status(&mut self) -> Result<u16, I2C::Error> {
        self.read_configuration_2_bytes(CY8CMBR3XXX_PROX_STAT).await
    }

    /// Reads the full configuration register block.
    ///
    /// # Errors
    ///
    /// Returns [`I2C::Error`] if a bus error occurs.
    pub async fn read_all(&mut self) -> Result<[u8; CY8CMBR3108_CONFIG_SIZE], I2C::Error> {
        let mut read_buffer = [0u8; CY8CMBR3108_CONFIG_SIZE];
        self.i2c
            .write_read(self.address, &[0x00], &mut read_buffer)
            .await?;
        Ok(read_buffer)
    }

    async fn write_all(
        &mut self,
        register: u8,
        config: &[u8; CY8CMBR3108_CONFIG_SIZE],
    ) -> Result<(), I2C::Error> {
        let mut data = [0u8; CY8CMBR3108_CONFIG_SIZE + 1];
        data[0] = register;
        data[1..].copy_from_slice(config);

        self.i2c.write(self.address, &data).await?;
        Ok(())
    }

    async fn read_configuration_2_bytes(&mut self, register: u8) -> Result<u16, I2C::Error> {
        let mut read_buffer = [0u8; 2];
        self.i2c
            .write_read(self.address, &[register], &mut read_buffer)
            .await?;
        Ok(u16::from_le_bytes(read_buffer))
    }

    async fn read_configuration_1_byte(&mut self, register: u8) -> Result<u8, I2C::Error> {
        let mut read_buffer = [0u8; 1];
        self.i2c
            .write_read(self.address, &[register], &mut read_buffer)
            .await?;
        Ok(read_buffer[0])
    }

    async fn update_configuration(&mut self, register: u8, data: u8) -> Result<(), I2C::Error> {
        self.i2c.write(self.address, &[register, data]).await?;
        Ok(())
    }
}
