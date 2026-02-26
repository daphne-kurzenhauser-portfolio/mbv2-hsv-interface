#![no_main]
#![no_std]

use panic_rtt_target as _;
use rtt_target::{rtt_init_print, rprintln};

use cortex_m_rt::entry;
use embedded_hal::{
    digital::InputPin,
    delay::DelayNs, 
    digital::OutputPin
};
use microbit::{
    adc::Adc,
    board::Board,
    display::blocking::Display,
    hal::{
        timer::Timer,
        saadc::SaadcConfig,
        gpio::Level,
    },
};

/// Number of steps in the RGB PWM brightness scale.
const PWM_STEP_TOTAL: u32 = 100;
/// Length, in microseconds, of each PWM step.
const PWM_STEP_LENGTH_US: u32 = 100;
/// Maximum ADC value to clamp to
const ADC_CLAMP_MAX: i16 = 7500;

const DISPLAY_HUE: [[u8; 5]; 5] = [
    [0, 1, 0, 1, 0],
    [0, 1, 0, 1, 0],
    [0, 1, 1, 1, 0],
    [0, 1, 0, 1, 0],
    [0, 1, 0, 1, 0],
];

const DISPLAY_SATURATION: [[u8; 5]; 5] = [
    [0, 1, 1, 1, 0],
    [0, 1, 0, 0, 0],
    [0, 1, 1, 1, 0],
    [0, 0, 0, 1, 0],
    [0, 1, 1, 1, 0],
];

const DISPLAY_VALUE: [[u8; 5]; 5] = [
    [1, 0, 0, 0, 1],
    [1, 0, 0, 0, 1],
    [1, 1, 0, 1, 1],
    [0, 1, 0, 1, 0],
    [0, 0, 1, 0, 0],
];

fn calculate_interrupts(hsv: &(f32, f32, f32)) -> [(usize, u32); 3] {
    let mut index_max: usize = 0;
    let mut value_max: f32 = hsv.0;
    let mut index_mid: usize = 0;
    let mut value_mid: f32 = hsv.0;
    let mut index_min: usize = 0;
    let mut value_min: f32 = hsv.0;
    for (i, val) in hsv.iter().enumerate() {
        if val < value_min {
            index_min = i;
        } else if val > value_max {
            index_max = i;
        } else {
            index_mid = i;
        }
    }
    let min_step_len = value_min * PWM_STEP_TOTAL as f32 * PWM_STEP_LENGTH_US as f32;
    let mut min_interrupt_len: u32 = min_step_len as u32;

    let mid_step_len = value_mid * PWM_STEP_TOTAL as f32 * PWM_STEP_LENGTH_US as f32;
    let mut mid_interrupt_len: u32 = mid_step_len as u32 - min_interrupt_len;

    let max_step_len = value_max * PWM_STEP_TOTAL as f32 * PWM_STEP_LENGTH_US as f32;
    let mut max_interrupt_len: u32 = max_step_len as u32 - mid_interrupt_len;

    [(index_min, min_interrupt_len), (index_mid, mid_interrupt_len), (index_max, max_interrupt_len)]
}

#[entry]
fn main() -> ! {
    rtt_init_print!();
    let board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);
    let mut display = Display::new(board.display_pins);
    let mut button_a = board.buttons.button_a;
    let mut button_b = board.buttons.button_b;

    let mut pin_r = board.edge.e08.into_push_pull_output(Level::Low).degrade();
    let mut pin_g = board.edge.e09.into_push_pull_output(Level::Low).degrade();
    let mut pin_b = board.edge.e16.into_push_pull_output(Level::Low).degrade();
    //let mut pins = [pin_r.degrade(), pin_g.degrade(), pin_b.degrade()];

    let mut pot_adc = Adc::new(board.ADC, SaadcConfig::default());
    let mut pot_pin = board.edge.e02.into_pullup_input();

    let mut display_index = 0;
    let hsv_display_states = [DISPLAY_HUE, DISPLAY_SATURATION, DISPLAY_VALUE];
    let mut hsv_value: (f32, f32, f32) = (0.01, 0.01, 0.01);
    
    loop {
        if button_a.is_low().unwrap() {
            // adding 2 and subtracting 1 are same mod 3, so this lets us still use the usize type
            display_index = (display_index + 2) % 3; 
        } else if button_b.is_low().unwrap() {
            display_index = (display_index + 1) % 3;
        }

        let pot_read_val = pot_adc.read_channel(&mut pot_pin).unwrap().clamp(0,ADC_CLAMP_MAX);
        let pot_val_float: f32 = pot_read_val as f32 / ADC_CLAMP_MAX as f32;

        match display_index % 3 {
            0 => hsv_value.0 = pot_val_float,
            1 => hsv_value.1 = pot_val_float,
            2 => hsv_value.2 = pot_val_float,
            _ => (),
        }

        rprintln!("Current HSV: ({}, {}, {})", hsv_value.0, hsv_value.1, hsv_value.2);

        pin_r.set_high().unwrap();
        pin_g.set_high().unwrap();
        pin_b.set_high().unwrap();

        /*let r_step_count = hsv_value.0 * PWM_STEP_TOTAL as f32 * PWM_STEP_LENGTH_US as f32;
        let g_step_count = hsv_value.1 * PWM_STEP_TOTAL as f32 * PWM_STEP_LENGTH_US as f32;
        let b_step_count = hsv_value.2 * PWM_STEP_TOTAL as f32 * PWM_STEP_LENGTH_US as f32;

        rprintln!("Turning off RED after {} microseconds", r_step_count as u32);
        timer.delay_us(r_step_count as u32);
        pin_r.set_low().unwrap();

        rprintln!("Turning off GREEN after {} microseconds", g_step_count as u32);
        timer.delay_us(g_step_count as u32);
        pin_g.set_low().unwrap();

        rprintln!("Turning off BLUE after {} microseconds", b_step_count as u32);
        timer.delay_us(b_step_count as u32);
        pin_b.set_low().unwrap();*/

        display.show(&mut timer, hsv_display_states[display_index], 100);
    }
}
