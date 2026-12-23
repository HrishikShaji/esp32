use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::ledc::{config::TimerConfig, LedcDriver, LedcTimerDriver, Resolution};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::units::Hertz;

fn main() {
    esp_idf_svc::sys::link_patches();

    let p = Peripherals::take().unwrap();
    let timer = LedcTimerDriver::new(
        p.ledc.timer1,
        &TimerConfig::new()
            .frequency(Hertz(50))
            .resolution(Resolution::Bits14),
    )
    .unwrap();
    let mut servo_1 = LedcDriver::new(p.ledc.channel3, &timer, p.pins.gpio2).unwrap();
    let mut servo_2 = LedcDriver::new(p.ledc.channel4, &timer, p.pins.gpio4).unwrap();
    let mut servo_3 = LedcDriver::new(p.ledc.channel5, &timer, p.pins.gpio5).unwrap();
    let mut servo_4 = LedcDriver::new(p.ledc.channel6, &timer, p.pins.gpio18).unwrap();
    let mut servo_5 = LedcDriver::new(p.ledc.channel7, &timer, p.pins.gpio19).unwrap();
    let mut servo_6 = LedcDriver::new(p.ledc.channel2, &timer, p.pins.gpio21).unwrap();
    loop {
        // Same positions as your Arduino sketch: 0, 90, 180
        for pulse_us in [544, 1472, 2400] {
            let duty = pulse_us * servo_1.get_max_duty() / 20_000;
            servo_1.set_duty(duty).unwrap();
            servo_2.set_duty(duty).unwrap();
            servo_3.set_duty(duty).unwrap();
            servo_4.set_duty(duty).unwrap();
            servo_5.set_duty(duty).unwrap();
            servo_6.set_duty(duty).unwrap();
            FreeRtos::delay_ms(1000);
        }
    }
}
