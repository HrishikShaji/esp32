use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::{PinDriver, Pull};
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    // Rotary encoder input pins
    // Rotary encoder input pins with internal pull-ups
    let clk = PinDriver::input(peripherals.pins.gpio18, Pull::Up)?;
    let dt = PinDriver::input(peripherals.pins.gpio19, Pull::Up)?;
    let sw = PinDriver::input(peripherals.pins.gpio21, Pull::Up)?;
    // Enable internal pull-up resistors
    // clk.set_pull(Pull::Up)?;
    // dt.set_pull(Pull::Up)?;

    let mut previous_state = ((clk.is_high() as u8) << 1) | (dt.is_high() as u8);

    let mut position: i32 = 0;
    let mut transitions: i32 = 0;

    // Quadrature transition lookup table
    let transition_table: [i8; 16] = [0, 1, -1, 0, -1, 0, 0, 1, 1, 0, 0, -1, 0, -1, 1, 0];

    println!("Rotary encoder started!");

    loop {
        let clk_state = clk.is_high() as u8;
        let dt_state = dt.is_high() as u8;

        let current_state = (clk_state << 1) | dt_state;

        let index = ((previous_state << 2) | current_state) as usize;

        let movement = transition_table[index];

        if movement != 0 {
            transitions += i32::from(movement);

            // Normally, one detent corresponds to four transitions.
            if transitions >= 4 {
                position += 1;
                transitions = 0;

                println!("Clockwise | Position: {}", position);
            } else if transitions <= -4 {
                position -= 1;
                transitions = 0;

                println!("Counterclockwise | Position: {}", position);
            }
        }

        previous_state = current_state;

        FreeRtos::delay_ms(1);
    }
}
