use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::peripherals::Peripherals;

use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};

pub struct Button<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> Button<'d> {
    pub fn new<P>(pin: P) -> anyhow::Result<Self>
    where
        P: InputPin + 'd,
    {
        let pin = PinDriver::input(pin, Pull::Up)?;

        Ok(Self { pin })
    }

    /// Returns true while the button is pressed.
    pub fn is_pressed(&self) -> bool {
        self.pin.is_low()
    }

    /// Returns true while the button is released.
    pub fn is_released(&self) -> bool {
        self.pin.is_high()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let button = Button::new(peripherals.pins.gpio18)?;

    println!("Button module initialized!");
    println!("Press the button...");

    loop {
        if button.is_pressed() {
            println!("BUTTON PRESSED!");
        } else {
            println!("Button released");
        }

        FreeRtos::delay_ms(200);
    }
}
