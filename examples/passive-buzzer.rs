use anyhow::{bail, Result};
use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::OutputPin;
use esp_idf_hal::ledc::{
    config::TimerConfig, LedcChannel, LedcDriver, LedcTimer, LedcTimerDriver, LowSpeed, Resolution,
};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::units::Hertz;

pub struct PassiveBuzzer<'d> {
    timer: LedcTimerDriver<'d, LowSpeed>,
    driver: LedcDriver<'d>,
    volume: u8,
}

impl<'d> PassiveBuzzer<'d> {
    pub fn new(
        channel: impl LedcChannel<SpeedMode = LowSpeed> + 'd,
        timer: impl LedcTimer<SpeedMode = LowSpeed> + 'd,
        pin: impl OutputPin + 'd,
    ) -> Result<Self> {
        let timer = LedcTimerDriver::new(
            timer,
            &TimerConfig::default()
                .frequency(Hertz(2000))
                .resolution(Resolution::Bits11),
        )?;

        let mut driver = LedcDriver::new(channel, &timer, pin)?;

        // Start silent
        driver.set_duty(0)?;

        Ok(Self {
            timer,
            driver,
            volume: 50,
        })
    }

    /// Play a tone at the requested frequency. 0 means silence.
    pub fn play(&mut self, frequency: u32) -> Result<()> {
        if frequency == 0 {
            return self.stop();
        }

        if !(40..=20_000).contains(&frequency) {
            bail!("Frequency must be between 40 and 20000 Hz");
        }

        self.timer.set_frequency(Hertz(frequency))?;

        // Volume 0-100 maps to duty 0-50%
        let duty = self.driver.get_max_duty() * self.volume as u32 / 200;
        self.driver.set_duty(duty)?;

        Ok(())
    }

    /// Stop producing sound.
    pub fn stop(&mut self) -> Result<()> {
        self.driver.set_duty(0)?;
        Ok(())
    }

    /// Set volume from 0 to 100. Takes effect on the next `play`.
    pub fn set_volume(&mut self, volume: u8) -> Result<()> {
        if volume > 100 {
            bail!("Volume must be between 0 and 100");
        }

        self.volume = volume;

        if volume == 0 {
            self.stop()?;
        }

        Ok(())
    }

    /// Play a note for a specified duration.
    pub fn beep(&mut self, frequency: u32, duration_ms: u32) -> Result<()> {
        self.play(frequency)?;
        FreeRtos::delay_ms(duration_ms);
        self.stop()
    }
}

fn main() -> Result<()> {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let mut buzzer = PassiveBuzzer::new(
        peripherals.ledc.channel0,
        peripherals.ledc.timer0,
        peripherals.pins.gpio25,
    )?;

    println!("Playing passive buzzer...");

    buzzer.set_volume(100)?;
    buzzer.beep(1000, 500)?;
    buzzer.beep(1500, 500)?;
    buzzer.beep(2000, 500)?;

    println!("Finished!");

    Ok(())
}
