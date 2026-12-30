use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // Configure GPIO18 as input
    let mut tilt = PinDriver::input(peripherals.pins.gpio18, Pull::Up).unwrap();

    println!("Tilt switch sensor initialized!");

    loop {
        let state = tilt.is_high();

        if state {
            println!("Tilt switch: HIGH - Switch is OPEN");
        } else {
            println!("Tilt switch: LOW - Switch is CLOSED");
        }

        FreeRtos::delay_ms(200);
    }
}
