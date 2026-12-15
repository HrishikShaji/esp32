use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::PinDriver;
use esp_idf_hal::peripherals::Peripherals;

use esp32::components::led::Led;
use esp32::connections::wifi::simple_connect_wifi;
use heapless::String;

fn main() -> anyhow::Result<()> {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let led_pin = PinDriver::output(peripherals.pins.gpio5)?;

    let mut led = Led::new(led_pin);

    let ssid: String<32> = String::try_from("Airtel_Airtelwifi").unwrap();
    let password: String<64> = String::try_from("Hrishik@12345").unwrap();

    let _wifi = match simple_connect_wifi(peripherals.modem, ssid, password) {
        Ok(pair) => {
            println!("Wifi connection successfull");
            Some(pair)
        }
        Err(e) => {
            println!("Error connecting wifi {:?}", e);
            None
        }
    };

    loop {
        led.on();
        FreeRtos::delay_ms(1000);

        led.off();
        FreeRtos::delay_ms(1000);
    }
}
