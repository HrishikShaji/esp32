use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // KY-027 signal pin
    let mut sensor = PinDriver::input(peripherals.pins.gpio18, Pull::Up)?;

    // Enable internal pull-up
    // sensor.set_pull(Pull::Up)?;

    // KY-027 LED control pin
    let mut led = PinDriver::output(peripherals.pins.gpio19)?;

    println!("KY-027 Light Cup Sensor Started!");

    loop {
        let state = sensor.is_high();

        if state {
            println!("Tilt switch: HIGH");
            led.set_low()?;
        } else {
            println!("Tilt switch: LOW");
            led.set_high()?;
        }

        FreeRtos::delay_ms(200);
    }
}
