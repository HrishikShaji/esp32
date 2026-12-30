use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let mut touch = PinDriver::input(peripherals.pins.gpio18, Pull::Down)?;

    println!("KY-036 Metal Touch Sensor initialized");

    let mut previous_state = false;

    loop {
        let touched = touch.is_high();

        if touched && !previous_state {
            println!("TOUCH DETECTED!");
        }

        if !touched && previous_state {
            println!("Touch released!");
        }

        previous_state = touched;

        FreeRtos::delay_ms(50);
    }
}
