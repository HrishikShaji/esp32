use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::PinDriver;
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // Connect relay IN to GPIO18
    let mut relay = PinDriver::output(peripherals.pins.gpio18)?;

    println!("Relay test started");

    loop {
        // Relay ON (active HIGH)
        relay.set_high()?;
        println!("Relay ON");

        FreeRtos::delay_ms(2000);

        // Relay OFF
        relay.set_low()?;
        println!("Relay OFF");

        FreeRtos::delay_ms(2000);
    }
}
