use esp_idf_hal::adc::attenuation::DB_12;
use esp_idf_hal::adc::oneshot::{config::AdcChannelConfig, AdcChannelDriver, AdcDriver};
use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::peripherals::Peripherals;

pub struct AnalogTemp {
    pub fixed_resistance: f32,
    pub nominal_resistance: f32,
    pub nominal_temperature: f32,
    pub beta: f32,
}

impl AnalogTemp {
    pub fn new() -> Self {
        Self {
            fixed_resistance: 10_000.0,
            nominal_resistance: 10_000.0,
            nominal_temperature: 298.15,
            beta: 3950.0,
        }
    }

    pub fn read_raw(&self, raw: u16) -> u16 {
        raw
    }

    pub fn read_voltage(&self, raw: u16, reference_voltage: f32) -> f32 {
        (raw as f32 / 4095.0) * reference_voltage
    }

    pub fn read_resistance(&self, raw: u16) -> Option<f32> {
        if raw == 0 || raw >= 4095 {
            return None;
        }

        Some(self.fixed_resistance * raw as f32 / (4095.0 - raw as f32))
    }

    pub fn read_temperature(&self, raw: u16) -> Option<f32> {
        let resistance = self.read_resistance(raw)?;

        let ratio = resistance / self.nominal_resistance;

        let temperature_kelvin = 1.0 / (1.0 / self.nominal_temperature + (ratio.ln() / self.beta));

        Some(temperature_kelvin - 273.15)
    }

    pub fn to_fahrenheit(&self, celsius: f32) -> f32 {
        (celsius * 9.0 / 5.0) + 32.0
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let adc = AdcDriver::new(peripherals.adc1)?;

    let config = AdcChannelConfig {
        attenuation: DB_12,
        ..Default::default()
    };

    let mut adc_pin = AdcChannelDriver::new(&adc, peripherals.pins.gpio34, &config)?;

    let sensor = AnalogTemp::new();

    loop {
        let raw = adc.read_raw(&mut adc_pin)?;

        let voltage = sensor.read_voltage(raw, 3.3);

        match sensor.read_temperature(raw) {
            Some(celsius) => {
                let fahrenheit = sensor.to_fahrenheit(celsius);

                println!("KY-013 Analog Temperature Sensor");
                println!("--------------------------------");
                println!("ADC Raw: {}", raw);
                println!("Voltage: {:.3} V", voltage);
                println!("Temperature: {:.2} °C", celsius);
                println!("Temperature: {:.2} °F", fahrenheit);
            }
            None => {
                println!("Invalid sensor reading: {}", raw);
            }
        }

        println!("--------------------------------");

        FreeRtos::delay_ms(1000);
    }
}
