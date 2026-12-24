use std::sync::{Arc, Mutex};

use esp32::connections::wifi::simple_connect_wifi;
use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::ledc::{config::TimerConfig, LedcDriver, LedcTimerDriver, Resolution};
use esp_idf_hal::peripherals::Peripherals;
use esp_idf_hal::units::Hertz;
use esp_idf_svc::http::server::EspHttpServer;
use heapless::String;

type Servos = Arc<Mutex<Vec<LedcDriver<'static>>>>;

pub fn simple_init_server() -> anyhow::Result<EspHttpServer<'static>, anyhow::Error> {
    let mut server = EspHttpServer::new(&Default::default()).unwrap();
    Ok(server)
}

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

    let ssid: String<32> = String::try_from("Airtel_Airtelwifi").unwrap();
    let password: String<64> = String::try_from("Hrishik@12345").unwrap();

    let _wifi = match simple_connect_wifi(p.modem, ssid, password) {
        Ok(pair) => {
            println!("Wifi connection successfull");
            Some(pair)
        }
        Err(e) => {
            println!("Error connecting wifi {:?}", e);
            None
        }
    };
    let mut server = simple_init_server().unwrap();

    let _home_route = server.fn_handler(
        "/",
        embedded_svc::http::Method::Get,
        move |req| -> anyhow::Result<()> {
            let mut response = req.into_ok_response()?;
            response.write("hello from esp32".as_bytes())?;
            Ok(())
        },
    );

    fn init_zero(servo: &mut LedcDriver<'static>) {
        let duty = 544 * servo.get_max_duty() / 20_000;
        servo.set_duty(duty);
    }

    fn init_full(servo: &mut LedcDriver<'static>) {
        let duty = 2400 * servo.get_max_duty() / 20_000;
        servo.set_duty(duty);
    }

    fn test_servo(servo: &mut LedcDriver<'static>) {
        for pulse_us in [544, 1472, 2400] {
            let duty = pulse_us * servo.get_max_duty() / 20_000;
            servo.set_duty(duty).unwrap();
            FreeRtos::delay_ms(1000);
        }
    }

    let servos: Servos = Arc::new(Mutex::new(vec![
        servo_1, servo_2, servo_3, servo_4, servo_5, servo_6,
    ]));
    let servos_full = servos.clone();
    let test_servos = servos.clone();
    let _init_zero_route = server.fn_handler(
        "/zero",
        embedded_svc::http::Method::Get,
        move |_req| -> anyhow::Result<()> {
            for servo in servos.lock().unwrap().iter_mut() {
                init_zero(servo);
            }
            Ok(())
        },
    );
    let _init_full_route = server.fn_handler(
        "/full",
        embedded_svc::http::Method::Get,
        move |_req| -> anyhow::Result<()> {
            for servo in servos_full.lock().unwrap().iter_mut() {
                init_full(servo);
            }
            Ok(())
        },
    );

    let _test_servo_route = server.fn_handler(
        "/test",
        embedded_svc::http::Method::Post,
        move |mut req| -> anyhow::Result<()> {
            let mut buffer = [0u8; 32];

            let len = req.read(&mut buffer)?;

            let servo_number = std::str::from_utf8(&buffer[..len])?.trim().parse::<u8>()?;

            let index = (servo_number - 1) as usize;
            println!("Servo number: {}", servo_number);

            if let Some(servo) = test_servos.lock().unwrap().get_mut(index) {
                println!("servo found");
                test_servo(servo);
            } else {
                println!("invalid servo number");
            }
            Ok(())
        },
    );

    loop {
        // Same positions as your Arduino sketch: 0, 90, 180
        // for pulse_us in [544, 1472, 2400] {
        //     let duty = pulse_us * servo_1.get_max_duty() / 20_000;
        //     servo_1.set_duty(duty).unwrap();
        //     servo_2.set_duty(duty).unwrap();
        //     servo_3.set_duty(duty).unwrap();
        //     servo_4.set_duty(duty).unwrap();
        //     servo_5.set_duty(duty).unwrap();
        //     servo_6.set_duty(duty).unwrap();
        //     FreeRtos::delay_ms(1000);
        // }
        FreeRtos::delay_ms(1000);
    }
}
