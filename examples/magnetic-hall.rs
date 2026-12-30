use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // Configure GPIO18 as input
    let mut hall_sensor = PinDriver::input(peripherals.pins.gpio18, Pull::Up)?;

    // Enable internal pull-up
    // hall_sensor.set_pull(Pull::Up)?;

    println!("KY-003 Hall sensor initialized!");
    println!("Bring a magnet close to the sensor...");

    let mut previous_state = hall_sensor.is_high();

    loop {
        let current_state = hall_sensor.is_high();

        // Detect state changes
        if current_state != previous_state {
            if current_state {
                println!("Magnet removed!");
            } else {
                println!("Magnet detected!");
            }

            previous_state = current_state;
        }

        FreeRtos::delay_ms(20);
    }
}
