#![no_main]
#![no_std]

mod hsv;
mod scheduler;
use scheduler::PwmSchedule;

use panic_rtt_target as _;
use rtt_target::{rtt_init_print, rprintln};

use cortex_m_rt::entry;
use embedded_hal::{
    digital::InputPin,
    digital::OutputPin
};
use microbit::{
    board::Board,
    display::blocking::Display,
    hal::{
        timer::Timer,
        Saadc, saadc::SaadcConfig,
        gpio::{self, Level, Output, PushPull},
        pac::{self, interrupt},
    },
};
//use critical_section::Mutex;
use critical_section_lock_mut::LockMut;

/// Number of steps in the RGB PWM brightness scale.
const PWM_STEP_COUNT: f32 = 100.0;
/// Length, in microseconds, of each PWM step.
const PWM_STEP_LENGTH_US: f32 = 100.0;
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
    [0, 1, 0, 1, 0],
    [0, 1, 0, 1, 0],
    [0, 1, 0, 1, 0],
    [0, 1, 0, 1, 0],
    [0, 0, 1, 0, 0],
];

// Mutex locks for access to the LED pins and LED timers
static LED_TIMER: LockMut<Timer<pac::TIMER1>> = LockMut::new();
static PWM_SCHEDULE: LockMut<PwmSchedule> = LockMut::new();

// LED interrupt
#[interrupt]
fn TIMER1() {
}

#[entry]
fn main() -> ! {
    rtt_init_print!();
    let board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);

    // Configuring LED timers and pins
    let mut led_timer = Timer::new(board.TIMER1);
    led_timer.enable_interrupt();
    LED_TIMER.init(led_timer);

    let led_pin_r = board.edge.e08
        .into_push_pull_output(Level::High).degrade();
    let led_pin_g = board.edge.e09
        .into_push_pull_output(Level::High).degrade();
    let led_pin_b = board.edge.e16
        .into_push_pull_output(Level::High).degrade();

    // Displays and buttons
    let mut display = Display::new(board.display_pins);
    let mut button_a = board.buttons.button_a;
    let mut button_b = board.buttons.button_b;
    let mut display_index = 0; // this indexes over H, S, V
    let hsv_display_states = [DISPLAY_HUE, DISPLAY_SATURATION, DISPLAY_VALUE];

    // Color
    let mut hsv = hsv::Hsv { 
        h: 0.5, 
        s: 0.5, 
        v: 0.5 
    };
    let mut rgb: hsv::Rgb;

    // Potentiometer
    let mut pot_adc = Saadc::new(board.ADC, SaadcConfig::default());
    let mut pot_pin = board.edge.e02.into_pullup_input();

    unsafe { pac::NVIC::unmask(pac::Interrupt::TIMER1); }
    pac::NVIC::unpend(pac::Interrupt::TIMER1);
    
    loop {
        if button_a.is_low().unwrap() {
            // adding 2 and subtracting 1 are same mod 3
            display_index = (display_index + 2) % 3; 
        } else if button_b.is_low().unwrap() {
            display_index = (display_index + 1) % 3;
        }

        // The floor of the clamp is 1, mostly because dealing with normalized
        // HSV values of precisely 0 makes timer interrupts difficult
        let pot_read_val = pot_adc.read_channel(&mut pot_pin).unwrap()
            .clamp(1,ADC_CLAMP_MAX);
        let pot_val_float: f32 = pot_read_val as f32 / ADC_CLAMP_MAX as f32;

        match display_index % 3 {
            0 => hsv.h = pot_val_float,
            1 => hsv.s = pot_val_float,
            2 => hsv.v = pot_val_float,
            _ => (),
        }
        rgb = hsv.to_rgb();

        //rprintln!("Current HSV: ({}, {}, {})", hsv.h, hsv.s, hsv.v);

        // Color PWM ================

        display.show(&mut timer, hsv_display_states[display_index], 10);
    }
}
