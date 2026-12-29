use std::thread;
use std::time::Duration;

use esp_idf_hal::adc::attenuation::DB_12;
use esp_idf_hal::adc::oneshot::config::AdcChannelConfig;
use esp_idf_hal::adc::oneshot::{AdcChannelDriver, AdcDriver};
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let adc = AdcDriver::new(peripherals.adc1)?;

    let config = AdcChannelConfig {
        attenuation: DB_12,
        ..Default::default()
    };

    let mut sensor = AdcChannelDriver::new(&adc, peripherals.pins.gpio34, &config)?;

    println!("Place your finger on the KY-039.");
    println!("Keep it still. Stabilizing for 10 seconds...");

    let mut smooth = 0.0_f32;
    let mut baseline = 0.0_f32;

    // Allow the sensor to stabilize.
    for i in 0..1000 {
        let raw = adc.read(&mut sensor)? as f32;

        if i == 0 {
            smooth = raw;
            baseline = raw;
        }

        smooth = smooth * 0.75 + raw * 0.25;
        baseline = baseline * 0.99 + smooth * 0.01;

        thread::sleep(Duration::from_millis(10));
    }

    println!("Stabilized! Reading pulse signal...");

    let mut counter = 0;

    loop {
        let raw = adc.read(&mut sensor)? as f32;

        smooth = smooth * 0.75 + raw * 0.25;
        baseline = baseline * 0.99 + smooth * 0.01;

        let pulse_signal = smooth - baseline;

        counter += 1;

        if counter >= 10 {
            println!("Pulse signal: {:.2}", pulse_signal);
            counter = 0;
        }

        thread::sleep(Duration::from_millis(10));
    }
}
