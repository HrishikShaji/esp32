use std::rc::Rc;
use std::sync::Arc;

use esp_idf_hal::gpio::{Output, OutputPin, PinDriver};
use esp_idf_hal::ledc::{LedcChannel, LedcDriver, LedcTimerDriver, LowSpeed};

pub struct Tb6612Fng<'d> {
    ain1: PinDriver<'d, Output>,
    ain2: PinDriver<'d, Output>,
    bin1: PinDriver<'d, Output>,
    bin2: PinDriver<'d, Output>,

    standby: PinDriver<'d, Output>,

    _timer: Arc<LedcTimerDriver<'d, LowSpeed>>,

    pwm_a: LedcDriver<'d>,
    pwm_b: LedcDriver<'d>,
}

impl<'d> Tb6612Fng<'d> {
    pub fn new<P1, P2, P3, P4, P5, PA, PB, CA, CB>(
        ain1_pin: P1,
        ain2_pin: P2,
        bin1_pin: P3,
        bin2_pin: P4,
        standby_pin: P5,
        pwm_a_pin: PA,
        pwm_b_pin: PB,
        timer: Arc<LedcTimerDriver<'d, LowSpeed>>,
        channel_a: CA,
        channel_b: CB,
    ) -> anyhow::Result<Self>
    where
        P1: OutputPin + 'd,
        P2: OutputPin + 'd,
        P3: OutputPin + 'd,
        P4: OutputPin + 'd,
        P5: OutputPin + 'd,
        PA: OutputPin + 'd,
        PB: OutputPin + 'd,
        CA: LedcChannel<SpeedMode = LowSpeed> + 'd,
        CB: LedcChannel<SpeedMode = LowSpeed> + 'd,
    {
        let ain1 = PinDriver::output(ain1_pin)?;
        let ain2 = PinDriver::output(ain2_pin)?;

        let bin1 = PinDriver::output(bin1_pin)?;
        let bin2 = PinDriver::output(bin2_pin)?;

        let mut standby = PinDriver::output(standby_pin)?;

        // Keep driver disabled during initialization.
        standby.set_low()?;

        let mut pwm_a = LedcDriver::new(channel_a, timer.clone(), pwm_a_pin)?;

        let mut pwm_b = LedcDriver::new(channel_b, timer.clone(), pwm_b_pin)?;

        pwm_a.set_duty(0)?;
        pwm_b.set_duty(0)?;

        standby.set_high()?;

        Ok(Self {
            ain1,
            ain2,
            bin1,
            bin2,
            standby,
            _timer: timer,
            pwm_a,
            pwm_b,
        })
    }

    fn set_speed(pwm: &mut LedcDriver<'d>, speed: u8) -> anyhow::Result<()> {
        let max_duty = pwm.get_max_duty();

        let duty = max_duty * speed.min(100) as u32 / 100;

        pwm.set_duty(duty)?;

        Ok(())
    }

    pub fn motor_a_forward(&mut self, speed: u8) -> anyhow::Result<()> {
        self.ain1.set_high()?;
        self.ain2.set_low()?;

        Self::set_speed(&mut self.pwm_a, speed)
    }

    pub fn motor_a_reverse(&mut self, speed: u8) -> anyhow::Result<()> {
        self.ain1.set_low()?;
        self.ain2.set_high()?;

        Self::set_speed(&mut self.pwm_a, speed)
    }

    pub fn motor_b_forward(&mut self, speed: u8) -> anyhow::Result<()> {
        self.bin1.set_high()?;
        self.bin2.set_low()?;

        Self::set_speed(&mut self.pwm_b, speed)
    }

    pub fn motor_b_reverse(&mut self, speed: u8) -> anyhow::Result<()> {
        self.bin1.set_low()?;
        self.bin2.set_high()?;

        Self::set_speed(&mut self.pwm_b, speed)
    }

    pub fn stop(&mut self) -> anyhow::Result<()> {
        self.pwm_a.set_duty(0)?;
        self.pwm_b.set_duty(0)?;

        Ok(())
    }

    pub fn brake(&mut self) -> anyhow::Result<()> {
        self.ain1.set_high()?;
        self.ain2.set_high()?;

        self.bin1.set_high()?;
        self.bin2.set_high()?;

        self.pwm_a.set_duty(self.pwm_a.get_max_duty())?;
        self.pwm_b.set_duty(self.pwm_b.get_max_duty())?;

        Ok(())
    }

    pub fn disable(&mut self) -> anyhow::Result<()> {
        self.stop()?;
        self.standby.set_low()?;

        Ok(())
    }

    pub fn enable(&mut self) -> anyhow::Result<()> {
        self.standby.set_high()?;

        Ok(())
    }
}
