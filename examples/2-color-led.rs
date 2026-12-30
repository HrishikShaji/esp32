use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Output, PinDriver};
use esp_idf_hal::peripherals::Peripherals;

use anyhow::Result;

struct TwoColorLed<'a> {
    signal: PinDriver<'a, Output>,
}

impl<'a> TwoColorLed<'a> {
    fn new(pin: esp_idf_hal::gpio::Gpio25<'a>) -> Result<Self> {
        Ok(Self {
            signal: PinDriver::output(pin)?,
        })
    }

    fn on(&mut self) -> Result<()> {
        self.signal.set_high()?;
        Ok(())
    }

    fn off(&mut self) -> Result<()> {
        self.signal.set_low()?;
        Ok(())
    }

    fn toggle(&mut self) -> Result<()> {
        if self.signal.is_set_high() {
            self.off()?;
        } else {
            self.on()?;
        }

        Ok(())
    }
}

fn main() -> Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let mut led = TwoColorLed::new(peripherals.pins.gpio25)?;

    loop {
        println!("LED ON");
        led.on()?;
        FreeRtos::delay_ms(1000);

        println!("LED OFF");
        led.off()?;
        FreeRtos::delay_ms(1000);

        println!("LED TOGGLE");
        led.toggle()?;
        FreeRtos::delay_ms(1000);
    }
}
