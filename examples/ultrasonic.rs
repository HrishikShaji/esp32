use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::peripherals::Peripherals;

use std::hint::spin_loop;
use std::time::{Duration, Instant};

use anyhow::{anyhow, Result};

use esp_idf_hal::gpio::{Input, InputPin, Output, OutputPin, PinDriver, Pull};

pub struct Ultrasonic<'d> {
    trig: PinDriver<'d, Output>,
    echo: PinDriver<'d, Input>,
}

impl<'d> Ultrasonic<'d> {
    pub fn new<T, E>(trig_pin: T, echo_pin: E) -> Result<Self>
    where
        T: OutputPin + 'd,
        E: InputPin + 'd,
    {
        let mut trig = PinDriver::output(trig_pin)?;
        let echo = PinDriver::input(echo_pin, Pull::Floating)?;

        trig.set_low()?;

        Ok(Self { trig, echo })
    }

    pub fn measure_cm(&mut self) -> Result<Option<f32>> {
        // Ensure trigger starts LOW.
        self.trig.set_low()?;

        let start = Instant::now();

        while start.elapsed() < Duration::from_micros(2) {
            spin_loop();
        }

        // Send 10us trigger pulse.
        self.trig.set_high()?;

        let start = Instant::now();

        while start.elapsed() < Duration::from_micros(10) {
            spin_loop();
        }

        self.trig.set_low()?;

        // Wait for ECHO to become HIGH.
        let timeout = Instant::now();

        while !self.echo.is_high() {
            if timeout.elapsed() > Duration::from_millis(30) {
                return Ok(None);
            }

            spin_loop();
        }

        // Measure duration of ECHO HIGH.
        let pulse_start = Instant::now();

        while self.echo.is_high() {
            if pulse_start.elapsed() > Duration::from_millis(30) {
                return Ok(None);
            }

            spin_loop();
        }

        let pulse_duration = pulse_start.elapsed().as_micros() as f32;

        // Convert pulse duration to centimetres.
        let distance = pulse_duration / 58.0;

        Ok(Some(distance))
    }

    pub fn measure_mm(&mut self) -> Result<Option<f32>> {
        Ok(self.measure_cm()?.map(|cm| cm * 10.0))
    }

    pub fn is_object_detected(&mut self, threshold_cm: f32) -> Result<bool> {
        match self.measure_cm()? {
            Some(distance) => Ok(distance <= threshold_cm),
            None => Err(anyhow!("Ultrasonic measurement timed out")),
        }
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // GPIO32 = TRIG
    // GPIO33 = ECHO (through voltage divider)

    let mut ultrasonic = Ultrasonic::new(peripherals.pins.gpio32, peripherals.pins.gpio33)?;

    println!("Ultrasonic sensor started!");

    loop {
        match ultrasonic.measure_cm()? {
            Some(distance) => {
                println!("Distance: {:.2} cm", distance);

                if distance < 10.0 {
                    println!("WARNING: Object very close!");
                } else if distance < 30.0 {
                    println!("Object nearby");
                } else {
                    println!("Path clear");
                }
            }

            None => {
                println!("No echo received / Out of range");
            }
        }

        // Avoid triggering the sensor too frequently.
        FreeRtos::delay_ms(100);
    }
}
