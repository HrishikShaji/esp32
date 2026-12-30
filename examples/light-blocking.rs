use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

pub struct LightBlocking<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> LightBlocking<'d> {
    pub fn new(pin: impl InputPin + 'd) -> anyhow::Result<Self> {
        let pin = PinDriver::input(pin, Pull::Up)?;
        Ok(Self { pin })
    }

    pub fn is_blocked(&self) -> bool {
        self.pin.is_low()
    }

    pub fn is_clear(&self) -> bool {
        !self.is_blocked()
    }

    pub fn read(&self) -> bool {
        self.is_blocked()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take()?;
    let sensor = LightBlocking::new(peripherals.pins.gpio19)?;

    loop {
        if sensor.is_blocked() {
            println!("LIGHT BLOCKED!");
        } else {
            println!("LIGHT RECEIVED");
        }

        FreeRtos::delay_ms(200);
    }
}
