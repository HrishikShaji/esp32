use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::PinDriver;
use esp_idf_hal::peripherals::Peripherals;

use esp32::components::led::Led;

fn main() -> anyhow::Result<()> {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let led_pin = PinDriver::output(peripherals.pins.gpio5)?;

    let mut led = Led::new(led_pin);

    loop {
        led.on();
        FreeRtos::delay_ms(1000);

        led.off();
        FreeRtos::delay_ms(1000);
    }
}
