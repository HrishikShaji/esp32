use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::peripherals::Peripherals;

use mousefood::{EmbeddedBackend, EmbeddedBackendConfig};
use ratatui::Terminal;

use ssd1306::{mode::BufferedGraphicsMode, prelude::*, size::DisplaySize128x64, Ssd1306};

use esp32::components::display_ui::render;
use esp32::components::oled::initiate_display;
use esp_idf_hal::i2c::I2cDriver;

fn main() {
    esp_idf_svc::sys::link_patches();
    esp_idf_hal::sys::link_patches();

    esp_idf_svc::log::EspLogger::initialize_default();

    let peripherals = Peripherals::take().unwrap();

    let sda = peripherals.pins.gpio21;
    let scl = peripherals.pins.gpio22;
    let i2c_driver = peripherals.i2c0;

    let mut oled_display = initiate_display(sda, scl, i2c_driver);

    let config = EmbeddedBackendConfig {
        flush_callback: Box::new(
            |display: &mut Ssd1306<
                I2CInterface<I2cDriver<'static>>,
                DisplaySize128x64,
                BufferedGraphicsMode<DisplaySize128x64>,
            >| {
                if let Err(e) = display.flush() {
                    println!("OLED flush failed: {:?}", e);
                }
            },
        ),
        ..Default::default()
    };

    let backend = EmbeddedBackend::new(&mut oled_display, config);

    let mut terminal = Terminal::new(backend).unwrap();

    loop {
        log::info!("Drawing OLED frame");

        terminal.draw(render).unwrap();

        FreeRtos::delay_ms(1000);
    }
}
