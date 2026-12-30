use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::peripherals::Peripherals;

use esp_idf_hal::gpio::{Input, PinDriver, Pull};

pub struct BallSwitch<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> BallSwitch<'d> {
    pub fn new(pin: impl esp_idf_hal::gpio::InputPin + 'd) -> anyhow::Result<Self> {
        let mut pin = PinDriver::input(pin, Pull::Up)?;

        Ok(Self { pin })
    }

    /// Returns true when the ball switch is closed.
    pub fn is_closed(&self) -> anyhow::Result<bool> {
        Ok(self.pin.is_low())
    }

    /// Returns true when the module detects a tilt.
    pub fn is_tilted(&self) -> anyhow::Result<bool> {
        self.is_closed()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let ball_switch = BallSwitch::new(peripherals.pins.gpio18)?;

    println!("Ball switch initialized!");
    println!("Tilt the sensor to test it.");

    loop {
        if ball_switch.is_tilted()? {
            println!("TILT DETECTED!");
        } else {
            println!("Normal position");
        }

        FreeRtos::delay_ms(200);
    }
}
