use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

pub struct Tap<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> Tap<'d> {
    pub fn new(pin: impl InputPin + 'd) -> anyhow::Result<Self> {
        let pin = PinDriver::input(pin, Pull::Up)?;
        Ok(Self { pin })
    }

    pub fn is_tapped(&self) -> bool {
        self.pin.is_low()
    }

    pub fn wait_for_tap(&self) {
        while !self.is_tapped() {
            FreeRtos::delay_ms(5);
        }
    }

    pub fn wait_for_release(&self) {
        while self.is_tapped() {
            FreeRtos::delay_ms(5);
        }
    }

    pub fn read(&self) -> bool {
        self.is_tapped()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take()?;
    let tap = Tap::new(peripherals.pins.gpio18)?;

    loop {
        if tap.is_tapped() {
            println!("TAP DETECTED!");
            tap.wait_for_release();
        }

        FreeRtos::delay_ms(20);
    }
}
