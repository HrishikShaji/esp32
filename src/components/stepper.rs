use accel_stepper::Device;
use esp_idf_hal::gpio::{Output, OutputPin, PinDriver};

pub struct Stepper {
    p1: PinDriver<'static, Output>,
    p2: PinDriver<'static, Output>,
    p3: PinDriver<'static, Output>,
    p4: PinDriver<'static, Output>,
}

impl Device for Stepper {
    type Error = ();

    fn step(&mut self, ctx: &accel_stepper::StepContext) -> Result<(), Self::Error> {
        self.step(ctx.position);
        Ok(())
    }
}

impl Stepper {
    pub fn new<
        T: OutputPin + 'static,
        U: OutputPin + 'static,
        V: OutputPin + 'static,
        W: OutputPin + 'static,
    >(
        p1: T,
        p2: U,
        p3: V,
        p4: W,
    ) -> Self {
        Self {
            p1: PinDriver::output(p1).unwrap(),
            p2: PinDriver::output(p2).unwrap(),
            p3: PinDriver::output(p3).unwrap(),
            p4: PinDriver::output(p4).unwrap(),
        }
    }

    pub fn stop(&mut self) {
        self.p1.set_low();
        self.p2.set_low();
        self.p3.set_low();
        self.p4.set_low();
    }

    pub fn step(&mut self, step: i64) {
        if step % 4 == 0 {
            self.p1.set_high();
            self.p2.set_low();
            self.p3.set_low();
            self.p4.set_low();
        }
        if step % 4 == 1 {
            self.p1.set_low();
            self.p2.set_high();
            self.p3.set_low();
            self.p4.set_low();
        }
        if step % 4 == 2 {
            self.p1.set_low();
            self.p2.set_low();
            self.p3.set_high();
            self.p4.set_low();
        }
        if step % 4 == 3 {
            self.p1.set_low();
            self.p2.set_low();
            self.p3.set_low();
            self.p4.set_high();
        }
    }
}
