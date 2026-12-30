use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::OutputPin;
use esp_idf_hal::ledc::{
    config::TimerConfig, LedcChannel, LedcDriver, LedcTimer, LedcTimerDriver, LowSpeed, Resolution,
};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::units::*;

pub struct Buzzer<'d> {
    // Field order matters: the channel is dropped before the timer
    pwm: LedcDriver<'d>,
    timer: LedcTimerDriver<'d, LowSpeed>,
}

impl<'d> Buzzer<'d> {
    pub fn new<T, C>(pin: impl OutputPin + 'd, timer: T, channel: C) -> anyhow::Result<Self>
    where
        T: LedcTimer<SpeedMode = LowSpeed> + 'd,
        C: LedcChannel<SpeedMode = LowSpeed> + 'd,
    {
        let config = TimerConfig::new()
            .frequency(2000.Hz())
            .resolution(Resolution::Bits10);

        let timer = LedcTimerDriver::new(timer, &config)?;
        let pwm = LedcDriver::new(channel, &timer, pin)?;

        Ok(Self { pwm, timer })
    }

    /// Play a tone at the specified frequency.
    pub fn play(&mut self, frequency: u32) -> anyhow::Result<()> {
        self.timer.set_frequency(Hertz(frequency))?;
        self.pwm.set_duty(self.pwm.get_max_duty() / 2)?;
        Ok(())
    }

    /// Stop the buzzer.
    pub fn stop(&mut self) -> anyhow::Result<()> {
        self.pwm.set_duty(0)?;
        Ok(())
    }

    /// Play a tone for a specified duration.
    pub fn beep(&mut self, frequency: u32, duration_ms: u32) -> anyhow::Result<()> {
        self.play(frequency)?;
        FreeRtos::delay_ms(duration_ms);
        self.stop()
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let mut buzzer = Buzzer::new(
        peripherals.pins.gpio25,
        peripherals.ledc.timer0,
        peripherals.ledc.channel0,
    )?;

    loop {
        for (frequency, pause_ms) in [(1000, 300), (2000, 300), (3000, 1000)] {
            println!("Playing {frequency} Hz");
            buzzer.beep(frequency, 500)?;
            FreeRtos::delay_ms(pause_ms);
        }
    }
}
