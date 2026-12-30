use esp_idf_hal::adc::{
    attenuation::DB_12,
    oneshot::{config::AdcChannelConfig, AdcChannelDriver, AdcDriver},
};

use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{Input, PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

const CALIBRATION_SAMPLES: usize = 100;
const DETECTION_THRESHOLD_MV: i32 = 30;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // ---------------------------------
    // Initialize analog Hall sensor
    // ---------------------------------

    let adc = AdcDriver::new(peripherals.adc1)?;

    let adc_config = AdcChannelConfig {
        attenuation: DB_12,
        ..Default::default()
    };

    // AO -> GPIO34
    let mut analog_hall = AdcChannelDriver::new(&adc, peripherals.pins.gpio34, &adc_config)?;

    // ---------------------------------
    // Initialize digital Hall sensor
    // ---------------------------------

    // DO -> GPIO27
    let mut digital_hall = PinDriver::input(peripherals.pins.gpio27, Pull::Up)?;

    // ---------------------------------
    // Calibrate analog baseline
    // ---------------------------------

    println!("================================");
    println!("     Linear Hall Sensor");
    println!("================================");

    println!("Calibrating analog sensor...");
    println!("Keep magnets away from the sensor.");

    let mut total: i64 = 0;

    for _ in 0..CALIBRATION_SAMPLES {
        let raw = adc.read_raw(&mut analog_hall)?;
        let voltage = adc.raw_to_mv(&analog_hall, raw)?;

        total += voltage as i64;

        FreeRtos::delay_ms(10);
    }

    let baseline = (total / CALIBRATION_SAMPLES as i64) as i32;

    println!("Calibration complete!");
    println!("Baseline: {} mV", baseline);
    println!("Detection threshold: {} mV", DETECTION_THRESHOLD_MV);

    println!("--------------------------------");

    // ---------------------------------
    // Continuous sensor monitoring
    // ---------------------------------

    loop {
        // Analog reading
        let raw = adc.read_raw(&mut analog_hall)?;
        let voltage = adc.raw_to_mv(&analog_hall, raw)?;

        let difference = voltage as i32 - baseline;

        // Digital reading
        let digital_state = digital_hall.is_high();

        println!(
            "AO Raw: {} | Voltage: {} mV | Change: {} mV | DO: {}",
            raw,
            voltage,
            difference,
            if digital_state { "HIGH" } else { "LOW" }
        );

        // Analog magnetic field detection
        if difference < -DETECTION_THRESHOLD_MV {
            println!("Analog: Significant negative voltage change");
        } else if difference > DETECTION_THRESHOLD_MV {
            println!("Analog: Significant positive voltage change");
        } else {
            println!("Analog: No significant magnetic change");
        }

        // Digital magnetic field detection
        if digital_state {
            println!("Digital: HIGH");
        } else {
            println!("Digital: LOW");
        }

        println!("--------------------------------");

        FreeRtos::delay_ms(200);
    }
}
