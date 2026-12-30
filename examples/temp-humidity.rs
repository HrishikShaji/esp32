use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::peripherals::Peripherals;

use esp_idf_hal::delay::Ets;
use esp_idf_hal::gpio::{InputOutput, InputPin, OutputPin, PinDriver, Pull};

use anyhow::{anyhow, Result};

pub struct Dht11<'d> {
    pin: PinDriver<'d, InputOutput>,
}

#[derive(Debug, Clone, Copy)]
pub struct Dht11Reading {
    pub temperature: f32,
    pub humidity: f32,
}

impl<'d> Dht11<'d> {
    pub fn new<P>(pin: P) -> Result<Self>
    where
        P: InputPin + OutputPin + 'd,
    {
        let pin = PinDriver::input_output(pin, Pull::Up)?;

        Ok(Self { pin })
    }

    fn wait_for_level(&self, level: bool) -> Result<()> {
        for _ in 0..100 {
            if self.pin.is_high() == level {
                return Ok(());
            }

            Ets::delay_us(1);
        }

        Err(anyhow!("DHT11 response timeout"))
    }

    fn read_bit(&self) -> Result<bool> {
        self.wait_for_level(true)?;

        let mut high_time = 0;

        while self.pin.is_high() {
            Ets::delay_us(1);
            high_time += 1;

            if high_time > 100 {
                return Err(anyhow!("DHT11 bit timeout"));
            }
        }

        Ok(high_time > 40)
    }

    pub fn read(&mut self) -> Result<Dht11Reading> {
        // Start signal
        self.pin.set_low()?;
        Ets::delay_us(18_000);

        self.pin.set_high()?;
        Ets::delay_us(30);

        // Sensor response
        self.wait_for_level(false)?;
        self.wait_for_level(true)?;
        self.wait_for_level(false)?;

        // Read 40 bits
        let mut data = [0u8; 5];

        for i in 0..40 {
            let bit = self.read_bit()?;

            if bit {
                data[i / 8] |= 1 << (7 - (i % 8));
            }
        }

        // Checksum validation
        let checksum = data[0]
            .wrapping_add(data[1])
            .wrapping_add(data[2])
            .wrapping_add(data[3]);

        if checksum != data[4] {
            return Err(anyhow!("DHT11 checksum mismatch"));
        }

        Ok(Dht11Reading {
            humidity: data[0] as f32 + data[1] as f32 / 10.0,
            temperature: data[2] as f32 + data[3] as f32 / 10.0,
        })
    }
}

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let mut sensor = Dht11::new(peripherals.pins.gpio4)?;

    loop {
        match sensor.read() {
            Ok(reading) => {
                println!("Temperature: {:.1} °C", reading.temperature);
                println!("Humidity: {:.1} %", reading.humidity);
            }

            Err(error) => {
                println!("DHT11 Error: {:?}", error);
            }
        }

        println!("--------------------------");

        // DHT11 should not be read more frequently than once per second.
        FreeRtos::delay_ms(2000);
    }
}
