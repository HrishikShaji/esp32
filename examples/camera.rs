use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::sys::{self, camera, esp};

fn main() -> anyhow::Result<()> {
    sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();

    let config = camera::camera_config_t {
        pin_pwdn: -1,
        pin_reset: -1,
        pin_xclk: 32,
        __bindgen_anon_1: camera::camera_config_t__bindgen_ty_1 { pin_sccb_sda: 21 },
        __bindgen_anon_2: camera::camera_config_t__bindgen_ty_2 { pin_sccb_scl: 22 },
        pin_d0: 36,
        pin_d1: 39,
        pin_d2: 34,
        pin_d3: 35,
        pin_d4: 25,
        pin_d5: 26,
        pin_d6: 27,
        pin_d7: 14,
        pin_vsync: 18,
        pin_href: 23,
        pin_pclk: 19,
        xclk_freq_hz: 8_000_000,
        ledc_timer: sys::ledc_timer_t_LEDC_TIMER_0,
        ledc_channel: sys::ledc_channel_t_LEDC_CHANNEL_0,
        pixel_format: camera::pixformat_t_PIXFORMAT_GRAYSCALE,
        frame_size: camera::framesize_t_FRAMESIZE_QVGA,
        fb_count: 1,
        fb_location: camera::camera_fb_location_t_CAMERA_FB_IN_DRAM,
        grab_mode: camera::camera_grab_mode_t_CAMERA_GRAB_WHEN_EMPTY,
        ..Default::default()
    };

    esp!(unsafe { camera::esp_camera_init(&config) })?;
    log::info!("Camera ready");

    // Discard early frames while exposure settles
    for _ in 0..10 {
        let fb = unsafe { camera::esp_camera_fb_get() };
        if !fb.is_null() {
            unsafe { camera::esp_camera_fb_return(fb) };
        }
        FreeRtos::delay_ms(100);
    }

    let fb = unsafe { camera::esp_camera_fb_get() };
    anyhow::ensure!(!fb.is_null(), "capture failed");

    let data = unsafe { core::slice::from_raw_parts((*fb).buf, (*fb).len) };
    println!("FRAME_START {}", data.len());
    for line in data.chunks(32) {
        for byte in line {
            print!("{byte:02x}");
        }
        println!();
        FreeRtos::delay_ms(1); // keeps the watchdog happy
    }
    println!("FRAME_END");

    unsafe { camera::esp_camera_fb_return(fb) };

    loop {
        FreeRtos::delay_ms(1000);
    }
}
