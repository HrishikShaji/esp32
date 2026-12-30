use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Output, OutputPin, PinDriver};
use esp_idf_hal::peripherals::Peripherals;

pub struct Laser<'d> {
    pin: PinDriver<'d, Output>,
}

impl<'d> Laser<'d> {
    pub fn new(pin: impl OutputPin + 'd) -> anyhow::Result<Self> {
        let pin = PinDriver::output(pin)?;
        Ok(Self { pin })
    }

    pub fn on(&mut self) -> anyhow::Result<()> {
        self.pin.set_high()?;
        Ok(())
    }

    pub fn off(&mut self) -> anyhow::Result<()> {
        self.pin.set_low()?;
        Ok(())
    }

    pub fn toggle(&mut self) -> anyhow::Result<()> {
        if self.pin.is_set_high() {
            self.off()
        } else {
            self.on()
        }
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;
    let mut laser = Laser::new(peripherals.pins.gpio18)?;

    loop {
        println!("Laser ON");
        laser.on()?;
        FreeRtos::delay_ms(1000);

        println!("Laser OFF");
        laser.off()?;
        FreeRtos::delay_ms(1000);
    }
}
