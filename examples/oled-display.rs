use esp32::components::oled::{initiate_display, render_text};
use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::peripherals::Peripherals;

fn main() {
    // It is necessary to call this function once. Otherwise, some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();
    esp_idf_hal::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();
    let peripherals = Peripherals::take().unwrap();
    //
    let sda = peripherals.pins.gpio21;
    let scl = peripherals.pins.gpio22;
    let i2c_driver = peripherals.i2c0;

    let mut oled_display = initiate_display(sda, scl, i2c_driver);
    // render_text(&mut display, "hello");

    println!("OLED should now be illuminated.");

    render_text(&mut oled_display, "hello");

    loop {
        FreeRtos::delay_ms(2);
    }
}
