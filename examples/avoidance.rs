use anyhow::Result;
use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

pub struct Avoid<'d> {
    pin: PinDriver<'d, Input>,
    active_low: bool,
}

impl<'d> Avoid<'d> {
    /// Create an obstacle avoidance sensor.
    /// Most LM393-based modules are active LOW.
    pub fn new(pin: impl InputPin + 'd) -> Result<Self> {
        let pin = PinDriver::input(pin, Pull::Up)?;

        Ok(Self {
            pin,
            active_low: true,
        })
    }

    /// Configure output polarity.
    pub fn with_active_low(mut self, active_low: bool) -> Self {
        self.active_low = active_low;
        self
    }

    /// Returns true when an obstacle is detected.
    pub fn is_obstacle_detected(&self) -> bool {
        self.pin.is_low() == self.active_low
    }

    /// Returns true when the path is clear.
    pub fn is_path_clear(&self) -> bool {
        !self.is_obstacle_detected()
    }
}

fn main() -> Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // Sensor OUT -> GPIO32
    let sensor = Avoid::new(peripherals.pins.gpio32)?;

    loop {
        if sensor.is_obstacle_detected() {
            println!("OBSTACLE DETECTED!");
        } else {
            println!("Path is clear");
        }

        FreeRtos::delay_ms(200);
    }
}
