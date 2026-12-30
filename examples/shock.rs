use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

pub struct Shock<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> Shock<'d> {
    pub fn new(pin: impl InputPin + 'd) -> anyhow::Result<Self> {
        let pin = PinDriver::input(pin, Pull::Up)?;

        Ok(Self { pin })
    }

    /// Returns true when a shock or vibration is detected.
    pub fn is_shocked(&self) -> bool {
        self.pin.is_low()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;
    let shock = Shock::new(peripherals.pins.gpio27)?;

    println!("KY-002 Shock Sensor");
    println!("Waiting for vibration...");

    loop {
        if shock.is_shocked() {
            println!("SHOCK DETECTED!");

            // Avoid repeatedly reporting the same vibration.
            FreeRtos::delay_ms(100);
        }

        FreeRtos::delay_ms(20);
    }
}
