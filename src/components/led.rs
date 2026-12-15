use esp_idf_hal::gpio::{Output, PinDriver};

pub struct Led<'a> {
    pin: PinDriver<'a, Output>,
}

impl<'a> Led<'a> {
    pub fn new(pin: PinDriver<'a, Output>) -> Self {
        Self { pin }
    }

    pub fn on(&mut self) {
        self.pin.set_high().unwrap();
    }

    pub fn off(&mut self) {
        self.pin.set_low().unwrap();
    }

    pub fn toggle(&mut self) {
        self.pin.toggle().unwrap();
    }
}
