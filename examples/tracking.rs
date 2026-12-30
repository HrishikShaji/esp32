use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::sys::EspError;

pub struct TrackingSensor<'d> {
    pin: PinDriver<'d, Input>,
    active_low: bool,
}

impl<'d> TrackingSensor<'d> {
    pub fn new(pin: impl InputPin + 'd, active_low: bool) -> Result<Self, EspError> {
        Ok(Self {
            // GPIO34 has no internal pull resistors
            pin: PinDriver::input(pin, Pull::Floating)?,
            active_low,
        })
    }

    // Returns the raw digital signal.
    pub fn read(&self) -> bool {
        self.pin.is_high()
    }

    // Returns true when the sensor detects the configured surface.
    pub fn is_detected(&self) -> bool {
        self.read() != self.active_low
    }

    pub fn is_line_detected(&self) -> bool {
        self.is_detected()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let sensor = TrackingSensor::new(peripherals.pins.gpio34, true)?;

    loop {
        println!("Raw: {}", sensor.read());

        if sensor.is_line_detected() {
            println!("LINE DETECTED");
        } else {
            println!("NO LINE");
        }

        println!("----------------------");

        FreeRtos::delay_ms(200);
    }
}
