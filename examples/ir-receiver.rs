use std::time::Instant;

use anyhow::{anyhow, Result};
use esp_idf_hal::cpu::Core;
use esp_idf_hal::delay::{Ets, FreeRtos};
use esp_idf_hal::gpio::{Input, InputPin, PinDriver, Pull};
use esp_idf_hal::ledc::{config::TimerConfig, LedcDriver, LedcTimerDriver};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::task::thread::ThreadSpawnConfiguration;
use esp_idf_hal::units::FromValueType;

#[derive(Debug, Clone, Copy)]
pub enum IrSignal {
    Code { address: u8, command: u8, raw: u32 },
    Repeat,
}

// ---------------- Receiver ----------------

pub struct IrReceiver<'d> {
    pin: PinDriver<'d, Input>,
}

impl<'d> IrReceiver<'d> {
    pub fn new<P: InputPin + 'd>(pin: P) -> Result<Self> {
        let pin = PinDriver::input(pin, Pull::Up)?;
        Ok(Self { pin })
    }

    fn wait_for_level(&self, target: bool, timeout_us: u32) -> Result<Option<u32>> {
        let start = Instant::now();

        loop {
            if self.pin.is_high() == target {
                return Ok(Some(start.elapsed().as_micros() as u32));
            }

            if start.elapsed().as_micros() >= timeout_us as u128 {
                return Ok(None);
            }

            std::hint::spin_loop();
        }
    }

    pub fn receive_nec(&self, timeout_us: u32) -> Result<Option<IrSignal>> {
        // Wait for the beginning of a frame (LOW).
        if self.wait_for_level(false, timeout_us)?.is_none() {
            return Ok(None);
        }

        // NEC start pulse: approximately 9 ms LOW.
        let start_low = self
            .wait_for_level(true, 12_000)?
            .ok_or_else(|| anyhow!("IR start pulse timeout"))?;

        if !(7_000..=11_000).contains(&start_low) {
            return Err(anyhow!("Invalid NEC start pulse: {} us", start_low));
        }

        let start_high = self
            .wait_for_level(false, 6_000)?
            .ok_or_else(|| anyhow!("IR start header timeout"))?;

        // Repeat frame: approximately 2.25 ms HIGH.
        if (1_500..=3_000).contains(&start_high) {
            return Ok(Some(IrSignal::Repeat));
        }

        // Normal header: approximately 4.5 ms HIGH.
        if !(3_500..=5_500).contains(&start_high) {
            return Err(anyhow!("Invalid NEC header: {} us", start_high));
        }

        let mut raw: u32 = 0;

        // Decode 32 bits, least significant bit first.
        for bit in 0..32 {
            let low = self
                .wait_for_level(true, 2_000)?
                .ok_or_else(|| anyhow!("IR data pulse timeout"))?;

            if !(300..=900).contains(&low) {
                return Err(anyhow!("Invalid NEC data pulse: {} us", low));
            }

            let high = self
                .wait_for_level(false, 2_500)?
                .ok_or_else(|| anyhow!("IR data space timeout"))?;

            if high > 1_000 {
                raw |= 1 << bit;
            }
        }

        let address = (raw & 0xFF) as u8;
        let command = ((raw >> 16) & 0xFF) as u8;

        Ok(Some(IrSignal::Code {
            address,
            command,
            raw,
        }))
    }
}

// ---------------- Transmitter ----------------

pub struct IrTransmitter<'d> {
    pwm: LedcDriver<'d>,
    duty: u32,
}

impl<'d> IrTransmitter<'d> {
    pub fn new(mut pwm: LedcDriver<'d>) -> Result<Self> {
        let duty = pwm.get_max_duty() / 3;

        // Keep the IR LED OFF initially.
        pwm.set_duty(0)?;

        Ok(Self { pwm, duty })
    }

    fn mark(&mut self, duration_us: u32) -> Result<()> {
        self.pwm.set_duty(self.duty)?;
        Ets::delay_us(duration_us);
        Ok(())
    }

    fn space(&mut self, duration_us: u32) -> Result<()> {
        self.pwm.set_duty(0)?;
        Ets::delay_us(duration_us);
        Ok(())
    }

    pub fn send_nec(&mut self, address: u8, command: u8) -> Result<()> {
        let raw: u32 = (address as u32)
            | ((!address as u32) << 8)
            | ((command as u32) << 16)
            | ((!command as u32) << 24);

        // NEC header.
        self.mark(9000)?;
        self.space(4500)?;

        // Transmit 32 bits, LSB first.
        for bit in 0..32 {
            self.mark(560)?;

            if (raw & (1 << bit)) != 0 {
                self.space(1690)?;
            } else {
                self.space(560)?;
            }
        }

        // Stop pulse.
        self.mark(560)?;
        self.pwm.set_duty(0)?;

        Ok(())
    }

    pub fn send_repeat(&mut self) -> Result<()> {
        self.mark(9000)?;
        self.space(2250)?;
        self.mark(560)?;
        self.pwm.set_duty(0)?;

        Ok(())
    }
}

// ---------------- Test ----------------

fn main() -> Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // Receiver module output on GPIO27.
    let ir = IrReceiver::new(peripherals.pins.gpio27)?;

    // IR LED driver on GPIO26, 38 kHz carrier.
    // `timer` must stay alive for as long as the PWM is used.
    let timer = LedcTimerDriver::new(
        peripherals.ledc.timer0,
        &TimerConfig::default().frequency(38.kHz().into()),
    )?;
    let pwm = LedcDriver::new(peripherals.ledc.channel0, &timer, peripherals.pins.gpio26)?;
    let mut tx = IrTransmitter::new(pwm)?;

    // Run the transmitter on core 1 so it doesn't disturb receiver timing.
    ThreadSpawnConfiguration {
        pin_to_core: Some(Core::Core1),
        ..Default::default()
    }
    .set()?;

    std::thread::Builder::new()
        .stack_size(8192)
        .spawn(move || loop {
            FreeRtos::delay_ms(1000);

            if let Err(e) = tx.send_nec(0x00, 0x45) {
                println!("IR send error: {}", e);
            }

            // Repeat frame follows about 40 ms after the full frame.
            FreeRtos::delay_ms(40);

            if let Err(e) = tx.send_repeat() {
                println!("IR repeat error: {}", e);
            }
        })?;

    println!("IR test started: sending address 0x00, command 0x45");

    loop {
        match ir.receive_nec(100_000) {
            Ok(Some(IrSignal::Code {
                address,
                command,
                raw,
            })) => {
                println!("IR CODE RECEIVED");
                println!("Address : 0x{:02X}", address);
                println!("Command : 0x{:02X}", command);
                println!("Raw     : 0x{:08X}", raw);
                println!("----------------------------");
            }

            Ok(Some(IrSignal::Repeat)) => {
                println!("Repeat signal");
            }

            Ok(None) => {}

            Err(e) => {
                println!("IR decode error: {}", e);
            }
        }

        FreeRtos::delay_ms(10);
    }
}
