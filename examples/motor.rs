use std::sync::{Arc, Mutex};

use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::ledc::config::TimerConfig;
use esp_idf_hal::ledc::{LedcTimerDriver, Resolution};
use esp_idf_hal::peripherals::Peripherals;

use esp32::components::motor::Tb6612Fng;
use esp_idf_hal::units::Hertz;

use esp32::connections::wifi::simple_connect_wifi;
use esp_idf_svc::http::server::EspHttpServer;
use heapless::String;

pub fn simple_init_server() -> anyhow::Result<EspHttpServer<'static>, anyhow::Error> {
    let mut server = EspHttpServer::new(&Default::default()).unwrap();
    Ok(server)
}
fn main() -> anyhow::Result<()> {
    esp_idf_hal::sys::link_patches();

    let peripherals = Peripherals::take().unwrap();

    let timer = Arc::new(LedcTimerDriver::new(
        peripherals.ledc.timer0,
        &TimerConfig::new()
            .frequency(Hertz(20_000))
            .resolution(Resolution::Bits10),
    )?);

    let mut motors = Tb6612Fng::new(
        peripherals.pins.gpio26, // AIN1
        peripherals.pins.gpio27, // AIN2
        peripherals.pins.gpio16, // BIN1
        peripherals.pins.gpio17, // BIN2
        peripherals.pins.gpio23, // STBY
        peripherals.pins.gpio25, // PWMA
        peripherals.pins.gpio14, // PWMB
        timer,
        peripherals.ledc.channel0,
        peripherals.ledc.channel1,
    )
    .unwrap();

    let mut motors = Arc::new(Mutex::new(motors));
    let mut motors_forward = motors.clone();
    let mut motors_reverse = motors.clone();
    let mut motors_speed = motors.clone();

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

    let _forward_route = server.fn_handler(
        "/forward",
        embedded_svc::http::Method::Get,
        move |req| -> anyhow::Result<()> {
            let mut response = req.into_ok_response()?;
            println!("Forward");

            motors_forward.lock().unwrap().motor_a_forward(200).unwrap();
            motors_forward.lock().unwrap().motor_b_forward(200).unwrap();
            Ok(())
        },
    );

    let _reverse_route = server.fn_handler(
        "/reverse",
        embedded_svc::http::Method::Get,
        move |req| -> anyhow::Result<()> {
            let mut response = req.into_ok_response()?;
            motors_reverse.lock().unwrap().motor_a_reverse(70)?;
            motors_reverse.lock().unwrap().motor_b_reverse(70)?;
            Ok(())
        },
    );

    let _stop_route = server.fn_handler(
        "/stop",
        embedded_svc::http::Method::Get,
        move |req| -> anyhow::Result<()> {
            let mut response = req.into_ok_response()?;
            motors.lock().unwrap().stop()?;
            Ok(())
        },
    );

    let _speed_test_route = server.fn_handler(
        "/speed",
        embedded_svc::http::Method::Post,
        move |mut req| -> anyhow::Result<()> {
            let mut buffer = [0u8; 32];

            let len = req.read(&mut buffer)?;

            let speed = std::str::from_utf8(&buffer[..len])?.trim().parse::<u8>()?;
            motors_speed.lock().unwrap().motor_a_forward(speed).unwrap();
            motors_speed.lock().unwrap().motor_b_forward(speed).unwrap();

            Ok(())
        },
    );
    loop {
        println!("Forward");

        // motors.motor_a_forward(70)?;
        // motors.motor_b_forward(70)?;

        FreeRtos::delay_ms(3000);

        println!("Reverse");

        // motors.motor_a_reverse(70)?;
        // motors.motor_b_reverse(70)?;

        FreeRtos::delay_ms(3000);

        println!("Stop");

        // motors.stop()?;

        FreeRtos::delay_ms(2000);
    }
}
