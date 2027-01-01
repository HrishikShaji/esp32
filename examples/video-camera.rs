use esp_idf_svc::hal::delay::FreeRtos;
use esp_idf_svc::sys::{self, camera, esp};

const UART: sys::uart_port_t = sys::uart_port_t_UART_NUM_0;

fn send(data: &[u8]) {
    unsafe { sys::uart_write_bytes(UART, data.as_ptr().cast(), data.len()) };
}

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

    esp!(unsafe { sys::uart_driver_install(UART, 256, 0, 0, core::ptr::null_mut(), 0) })?;
    esp!(unsafe { sys::uart_set_baudrate(UART, 921_600) })?;

    let mut small = vec![0u8; 160 * 120];
    loop {
        let fb = unsafe { camera::esp_camera_fb_get() };
        if fb.is_null() {
            FreeRtos::delay_ms(10);
            continue;
        }
        let data = unsafe { core::slice::from_raw_parts((*fb).buf, (*fb).len) };
        for y in 0..120 {
            for x in 0..160 {
                small[y * 160 + x] = data[y * 2 * 320 + x * 2];
            }
        }
        unsafe { camera::esp_camera_fb_return(fb) };

        send(b"\xAA\x55FRM"); // marks the start of a frame
        send(&small);
        FreeRtos::delay_ms(10);
    }
}
