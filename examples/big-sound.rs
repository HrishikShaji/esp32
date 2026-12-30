use esp_idf_hal::adc::attenuation::DB_12;
use esp_idf_hal::adc::oneshot::config::AdcChannelConfig;
use esp_idf_hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // ADC1 driver
    let adc = AdcDriver::new(peripherals.adc1)?;

    // ADC configuration
    let config = AdcChannelConfig {
        attenuation: DB_12,
        ..Default::default()
    };

    // Analog sound input: GPIO34
    let mut analog_pin = AdcChannelDriver::new(&adc, peripherals.pins.gpio34, &config)?;

    // Digital sound input: GPIO26
    let mut digital_pin = PinDriver::input(peripherals.pins.gpio26, Pull::Down)?;

    println!("Big Sound Sensor initialized!");

    loop {
        let analog_value = analog_pin.read()?;
        let digital_value = digital_pin.is_high();

        println!("Analog: {}", analog_value);

        if digital_value {
            println!("LOUD SOUND DETECTED!");
        } else {
            println!("Quiet environment");
        }

        println!("-------------------------");

        FreeRtos::delay_ms(100);
    }
}
