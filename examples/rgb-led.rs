use anyhow::Result;

use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::ledc::{config::TimerConfig, LedcDriver, LedcTimerDriver, Resolution};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::units::Hertz;

fn set_rgb(
    red: &mut LedcDriver,
    green: &mut LedcDriver,
    blue: &mut LedcDriver,
    r: u8,
    g: u8,
    b: u8,
) -> Result<()> {
    // Convert 0-255 brightness into PWM duty
    let r_duty = red.get_max_duty() * r as u32 / 255;
    let g_duty = green.get_max_duty() * g as u32 / 255;
    let b_duty = blue.get_max_duty() * b as u32 / 255;

    red.set_duty(r_duty)?;
    green.set_duty(g_duty)?;
    blue.set_duty(b_duty)?;

    Ok(())
}

fn main() -> Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // PWM configuration
    let config = TimerConfig::new()
        .frequency(Hertz(5000))
        .resolution(Resolution::Bits8);

    // Create LEDC timers
    let timer_r = LedcTimerDriver::new(peripherals.ledc.timer0, &config)?;

    let timer_g = LedcTimerDriver::new(peripherals.ledc.timer1, &config)?;

    let timer_b = LedcTimerDriver::new(peripherals.ledc.timer2, &config)?;

    // Create RGB LED PWM drivers
    let mut red = LedcDriver::new(peripherals.ledc.channel0, timer_r, peripherals.pins.gpio25)?;

    let mut green = LedcDriver::new(peripherals.ledc.channel1, timer_g, peripherals.pins.gpio26)?;

    let mut blue = LedcDriver::new(peripherals.ledc.channel2, timer_b, peripherals.pins.gpio27)?;

    loop {
        // RED
        println!("Red");
        set_rgb(&mut red, &mut green, &mut blue, 255, 0, 0)?;
        FreeRtos::delay_ms(1000);

        // GREEN
        println!("Green");
        set_rgb(&mut red, &mut green, &mut blue, 0, 255, 0)?;
        FreeRtos::delay_ms(1000);

        // BLUE
        println!("Blue");
        set_rgb(&mut red, &mut green, &mut blue, 0, 0, 255)?;
        FreeRtos::delay_ms(1000);

        // YELLOW
        println!("Yellow");
        set_rgb(&mut red, &mut green, &mut blue, 255, 255, 0)?;
        FreeRtos::delay_ms(1000);

        // CYAN
        println!("Cyan");
        set_rgb(&mut red, &mut green, &mut blue, 0, 255, 255)?;
        FreeRtos::delay_ms(1000);

        // PURPLE
        println!("Purple");
        set_rgb(&mut red, &mut green, &mut blue, 128, 0, 255)?;
        FreeRtos::delay_ms(1000);

        // WHITE
        println!("White");
        set_rgb(&mut red, &mut green, &mut blue, 255, 255, 255)?;
        FreeRtos::delay_ms(1000);

        // OFF
        println!("Off");
        set_rgb(&mut red, &mut green, &mut blue, 0, 0, 0)?;
        FreeRtos::delay_ms(1000);
    }
}
