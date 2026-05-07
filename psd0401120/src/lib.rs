// #![deny(warnings)]
#![no_std]

use embedded_hal::i2c::I2c;

pub enum SamplingFrequency {
    X1,
    X2,
    X4,
    Max,
}

pub enum PressureOverSampleRate {
    X1,
    X2,
    X4,
    X8,
    X16,
    X32,
    X64,
    X128,
}

pub enum TempOverSampleRate {
    X8,
    X16,
    X32,
    X64,
}

#[derive(Debug, thiserror::Error)]
pub enum SensorError {
    #[error("Unknown")]
    Unknown,
}

pub struct Psd0401120<I2C> {
    i2c: I2C,
}

impl<I2C: I2c> Psd0401120<I2C> {
    pub fn init(i2c: I2C) -> Result<Self, SensorError> {
        Ok(Self { i2c })
    }

    pub fn measure_temp(&mut self) -> Result<u32, SensorError> {
        let mut buf = [0u8; 2];
        self.i2c.read(0xA4, &mut buf);
        todo!()
    }
}
