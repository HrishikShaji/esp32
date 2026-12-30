use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

pub struct ReedSwitch<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> ReedSwitch<'d> {
    pub fn new(pin: impl InputPin + 'd) -> anyhow::Result<Self> {
        // The pull-up is configured here, so set_pull() isn't needed
        let pin = PinDriver::input(pin, Pull::Up)?;

        Ok(Self { pin })
    }

    /// Returns true when the magnet is detected.
    pub fn is_closed(&self) -> bool {
        self.pin.is_high()
    }

    /// Returns true when no magnet is detected.
    pub fn is_open(&self) -> bool {
        self.pin.is_low()
    }

    /// Returns the raw digital state.
    pub fn read(&self) -> bool {
        self.pin.is_high()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;
    let reed = ReedSwitch::new(peripherals.pins.gpio18)?;

    loop {
        if reed.is_closed() {
            println!("MAGNET DETECTED!");
        } else {
            println!("No magnet detected");
        }

        FreeRtos::delay_ms(300);
    }
}
