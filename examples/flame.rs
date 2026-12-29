use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take().unwrap();

    let flame_sensor_digital = PinDriver::input(peripherals.pins.gpio32, Pull::Up)?;
    let flame_sensor_analog = PinDriver::input(peripherals.pins.gpio34, Pull::Up)?;

    loop {
        if flame_sensor_digital.is_high() {
            println!("🔥 Flame detected!");
        } else {
            println!("No flame detected");
        }

        FreeRtos::delay_ms(500);
    }
}
