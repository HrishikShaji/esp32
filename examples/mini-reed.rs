use anyhow::Result;
use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

pub struct MiniReed<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> MiniReed<'d> {
    pub fn new(pin: impl InputPin + 'd) -> Result<Self> {
        // Pull-up keeps the signal HIGH when the reed contact is open.
        let pin = PinDriver::input(pin, Pull::Up)?;

        Ok(Self { pin })
    }

    /// Returns true when a magnet is detected.
    pub fn is_detected(&self) -> bool {
        self.pin.is_low()
    }

    /// Returns true when no magnet is detected.
    pub fn is_released(&self) -> bool {
        self.pin.is_high()
    }

    /// Returns true if the raw signal is HIGH.
    pub fn is_high(&self) -> bool {
        self.pin.is_high()
    }

    /// Returns true if the raw signal is LOW.
    pub fn is_low(&self) -> bool {
        self.pin.is_low()
    }
}

fn main() -> Result<()> {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take()?;
    let sensor = MiniReed::new(peripherals.pins.gpio18)?;

    loop {
        if sensor.is_detected() {
            println!("MAGNET DETECTED!");
        } else {
            println!("No magnet detected");
        }

        FreeRtos::delay_ms(200);
    }
}
