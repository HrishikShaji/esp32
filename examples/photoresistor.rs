use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

pub struct Photoresistor<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> Photoresistor<'d> {
    pub fn new(pin: impl InputPin + 'd) -> anyhow::Result<Self> {
        let pin = PinDriver::input(pin, Pull::Floating)?;

        Ok(Self { pin })
    }

    pub fn is_detecting_light(&self) -> bool {
        self.pin.is_high()
    }

    pub fn is_dark(&self) -> bool {
        !self.is_detecting_light()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let sensor = Photoresistor::new(peripherals.pins.gpio27)?;

    loop {
        if sensor.is_detecting_light() {
            println!("Light detected!");
        } else {
            println!("Dark environment!");
        }

        FreeRtos::delay_ms(500);
    }
}
