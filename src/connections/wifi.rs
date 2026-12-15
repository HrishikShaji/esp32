use std::time::{Duration, Instant};

use anyhow::{self};
use embedded_svc::wifi::{AuthMethod, ClientConfiguration, Configuration};
use esp_idf_hal::modem::Modem;
use esp_idf_svc::eventloop::{EspEventLoopType, EspSubscription, EspSystemEventLoop, System};
use esp_idf_svc::netif::IpEvent;
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::wifi::{EspWifi, WifiEvent};
use heapless::String;

pub fn scan_wifi(modem: Modem<'static>) -> anyhow::Result<(), anyhow::Error> {
    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let mut wifi = EspWifi::new(modem, sysloop, Some(nvs))?;
    match wifi.scan() {
        Ok(networks) => {
            println!("Networks found:{:?}", networks);
        }
        Err(err) => {
            log::error!("Wifi scan failed:{:?}", err);
        }
    }

    log::info!("scan complete");

    Ok(())
}

pub fn simple_connect_wifi(
    modem: Modem<'static>,
    ssid: String<32>,
    password: String<64>,
) -> anyhow::Result<(
    EspWifi<'static>,
    EspSubscription<'static, System>,
    EspSubscription<'static, System>,
)> {
    let sysloop = EspSystemEventLoop::take()?;
    let nvs = EspDefaultNvsPartition::take()?;

    let wifi_sub = sysloop.subscribe::<WifiEvent, _>(move |event| {
        println!("[WIFI EVENT] {:?}", event);
    })?;

    let ip_sub = sysloop.subscribe::<IpEvent, _>(move |event| {
        println!("[IP EVENT] {:?}", event);
    })?;

    let mut wifi = EspWifi::new(modem, sysloop, Some(nvs))?;

    wifi.set_configuration(&Configuration::Client(ClientConfiguration {
        ssid,
        auth_method: AuthMethod::WPAWPA2Personal,
        password,
        ..Default::default()
    }))?;

    wifi.start()?;
    wifi.connect()?;

    let timeout = Duration::from_secs(15);
    let start = Instant::now();

    while !wifi.is_connected()? {
        if start.elapsed() > timeout {
            anyhow::bail!("Wifi connection timed out");
        }
        // Yield so the event loop task and idle task can run
        std::thread::sleep(Duration::from_millis(100));
    }

    Ok((wifi, wifi_sub, ip_sub))
}
