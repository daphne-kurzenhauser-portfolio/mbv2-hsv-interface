#![no_main]
#![no_std]

mod hsv;

use panic_rtt_target as _;
use rtt_target::{rtt_init_print, rprintln};

use cortex_m_rt::entry;
use embedded_hal::{
    digital::InputPin,
    delay::DelayNs, 
    digital::OutputPin
};
use microbit::{
    board::Board,
    display::blocking::Display,
    hal::{
        timer::Timer,
        Saadc, saadc::SaadcConfig,
        gpio::{self, Level, Output, PushPull},
        gpiote::Gpiote,
        pac::{self, interrupt},
    },
};
use critical_section::Mutex;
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

/*fn calculate_interrupts(hsv: &(f32, f32, f32)) -> [(usize, u32); 3] {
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
}*/

/*#[interrupt]
fn GIOPTE() {

}*/

static LED_TIMER_R: LockMut<Timer<pac::TIMER1>> = LockMut::new();
static LED_TIMER_G: LockMut<Timer<pac::TIMER2>> = LockMut::new();
static LED_TIMER_B: LockMut<Timer<pac::TIMER3>> = LockMut::new();
static LED_PIN_R:   LockMut<gpio::Pin<Output<PushPull>>> = LockMut::new();
static LED_PIN_G:   LockMut<gpio::Pin<Output<PushPull>>> = LockMut::new();
static LED_PIN_B:   LockMut<gpio::Pin<Output<PushPull>>> = LockMut::new();

#[interrupt]
fn TIMER1() {
    LED_TIMER_R.with_lock(|led_timer_r| {
        led_timer_r.reset_event();
    });
    LED_PIN_R.with_lock(|led_pin_r| {
        led_pin_r.set_high().unwrap();
    });
}

#[interrupt]
fn TIMER2() {
    LED_TIMER_G.with_lock(|led_timer_g| {
        led_timer_g.reset_event();
    });
    LED_PIN_G.with_lock(|led_pin_g| {
        led_pin_g.set_high().unwrap();
    });
}

#[interrupt]
fn TIMER3() {
    LED_TIMER_B.with_lock(|led_timer_b| {
        led_timer_b.reset_event();
    });
    LED_PIN_B.with_lock(|led_pin_b| {
        led_pin_b.set_high().unwrap();
    });
}

#[entry]
fn main() -> ! {
    rtt_init_print!();
    let board = Board::take().unwrap();
    let mut timer = Timer::new(board.TIMER0);

    // Configuring LED timers and pins
    let mut led_timer_r = Timer::new(board.TIMER1);
    let mut led_timer_g = Timer::new(board.TIMER2);
    let mut led_timer_b = Timer::new(board.TIMER3);
    led_timer_r.enable_interrupt();
    led_timer_g.enable_interrupt();
    led_timer_b.enable_interrupt();
    LED_TIMER_R.init(led_timer_r);
    LED_TIMER_G.init(led_timer_g);
    LED_TIMER_B.init(led_timer_b);

    let mut led_pin_r = board.edge.e08
        .into_push_pull_output(Level::High).degrade();
    let mut led_pin_g = board.edge.e09
        .into_push_pull_output(Level::High).degrade();
    let mut led_pin_b = board.edge.e16
        .into_push_pull_output(Level::High).degrade();
    LED_PIN_R.init(led_pin_r);
    LED_PIN_G.init(led_pin_g);
    LED_PIN_B.init(led_pin_b);

    // Displays and buttons
    let mut display = Display::new(board.display_pins);
    let mut button_a = board.buttons.button_a;
    let mut button_b = board.buttons.button_b;
    let mut display_index = 0;
    let hsv_display_states = [DISPLAY_HUE, DISPLAY_SATURATION, DISPLAY_VALUE];

    // Color
    let mut hsv = hsv::Hsv { 
        h: 0.5, 
        s: 0.5, 
        v: 0.5 
    };
    let mut rgb = hsv.to_rgb();

    // Potentiometer
    let mut pot_adc = Saadc::new(board.ADC, SaadcConfig::default());
    let mut pot_pin = board.edge.e02.into_pullup_input();

    unsafe {
        pac::NVIC::unmask(pac::Interrupt::TIMER1);
        pac::NVIC::unmask(pac::Interrupt::TIMER2);
        pac::NVIC::unmask(pac::Interrupt::TIMER3);
    }
    pac::NVIC::unpend(pac::Interrupt::TIMER1);
    pac::NVIC::unpend(pac::Interrupt::TIMER2);
    pac::NVIC::unpend(pac::Interrupt::TIMER3);
    
    loop {
        if button_a.is_low().unwrap() {
            // adding 2 and subtracting 1 are same mod 3
            display_index = (display_index + 2) % 3; 
        } else if button_b.is_low().unwrap() {
            display_index = (display_index + 1) % 3;
        }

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

        rprintln!("Current HSV: ({}, {}, {})", hsv.h, hsv.s, hsv.v);

        // Color PWM ================
        
        let r_interrupt_us = (rgb.r * PWM_STEP_COUNT * PWM_STEP_LENGTH_US) as u32;
        let g_interrupt_us = (rgb.g * PWM_STEP_COUNT * PWM_STEP_LENGTH_US) as u32;
        let b_interrupt_us = (rgb.b * PWM_STEP_COUNT * PWM_STEP_LENGTH_US) as u32;

        LED_PIN_R.with_lock(|led_pin_r| {
            led_pin_r.set_low().unwrap();
        });
        LED_PIN_G.with_lock(|led_pin_g| {
            led_pin_g.set_low().unwrap();
        });
        LED_PIN_B.with_lock(|led_pin_b| {
            led_pin_b.set_low().unwrap();
        });

        LED_TIMER_R.with_lock(|led_timer_r| {
            led_timer_r.start(r_interrupt_us);
        });
        LED_TIMER_G.with_lock(|led_timer_g| {
            led_timer_g.start(g_interrupt_us);
        });
        LED_TIMER_B.with_lock(|led_timer_b| {
            led_timer_b.start(b_interrupt_us);
        });

        display.show(&mut timer, hsv_display_states[display_index], 10);
    }
}
