mod hsv;

use microbit::{
    hal:: {
        timer::Timer,
        gpio::{self, Level, Output, PushPull},
        gpiote::Gpiote,
        pac::{self, interrupt},
    },
};

pub struct PwmSchedule {
    pub pin_counter: usize,
    pub tick_counter: u32,
    pub pwm_schedule_us: [(usize, u32); 3],
    pub pwm_next_schedule_us: Option<[(usize, u32); 3]>,
    pub rgb_pins: [gpio::Pin<Output<PushPull>>; 3],
    pub timer: Timer<pac::Timer0>,
}

impl PwmSchedule {
    pub fn new<T>() -> Self {
        todo!()
    }

    pub fn create_schedule(&mut self, rgb: &hsv::Rgb) {
        let r_interrupt_us = (rgb.r * 10000) as u32;
        let g_interrupt_us = (rgb.g * 10000) as u32;
        let b_interrupt_us = (rgb.b * 10000) as u32;
        let r_schedule: (usize, u32) = (0, r_interrupt_us);
        let g_schedule: (usize, u32) = (1, g_interrupt_us);
        let b_schedule: (usize, u32) = (2, b_interrupt_us);

        if r_interrupt_us > g_interrupt_us && g_interrupt_us > b_interrupt_us {
            pwm_next_schedule_us[2] = r_schedule;
            pwm_next_schedule_us[1] = g_schedule;
            pwm_next_schedule_us[0] = b_schedule;
        } else if r_interrupt_us > b_interrupt_us && b_interrupt_us > g_interrupt_us {
            pwm_next_schedule_us[2] = r_schedule;
            pwm_next_schedule_us[1] = b_schedule;
            pwm_next_schedule_us[0] = g_schedule;
        } else if g_interrupt_us > r_interrupt_us && r_interrupt_us > b_interrupt_us {
            pwm_next_schedule_us[2] = g_schedule;
            pwm_next_schedule_us[1] = r_schedule;
            pwm_next_schedule_us[0] = b_schedule;
        } else if g_interrupt_us > b_interrupt_us && b_interrupt_us > r_interrupt_us {
            pwm_next_schedule_us[2] = g_schedule;
            pwm_next_schedule_us[1] = b_schedule;
            pwm_next_schedule_us[0] = r_schedule;
        } else if b_interrupt_us > r_interrupt_us && r_interrupt_us > g_interrupt_us {
            pwm_next_schedule_us[2] = b_schedule;
            pwm_next_schedule_us[1] = r_schedule;
            pwm_next_schedule_us[0] = g_schedule;
        } else if b_interrupt_us > g_interrupt_us && g_interrupt_us > r_interrupt_us {
            pwm_next_schedule_us[2] = b_schedule;
            pwm_next_schedule_us[1] = g_schedule;
            pwm_next_schedule_us[0] = r_schedule;
        } else {
            pwm_next_schedule_us[2] = r_schedule;
            pwm_next_schedule_us[1] = g_schedule;
            pwm_next_schedule_us[0] = b_schedule;
        }

        todo!()
    }

    pub fn take_step(&mut self) {
        match pin_counter {
            0 => {
                rgb_pins[0].set_low().unwrap();
                rgb_pins[1].set_low().unwrap();
                rgb_pins[2].set_low().unwrap();

                LED_TIMER.with_lock(|timer| {
                    timer.reset_event();
                    timer.start(pwm_schedule_us[0].1);
                });
                pin_counter = 1;
            }
            1 => {
                rgb_pins[pwm_schedule_us[0].0].set_high().unwrap();
                LED_TIMER.with_lock(|timer| {
                    timer.reset_event();
                    timer.start(pwm_schedule_us[1].1 - pwm_schedule_us[0].1);
                });
                pin_counter = 2;
            }
            2 => {
                rgb_pins[pwm_schedule_us[1].0].set_high().unwrap();
                LED_TIMER.with_lock(|timer| {
                    timer.reset_event();
                    timer.start(pwm_schedule_us[2].1 - pwm_schedule_us[1].1);
                });
                pin_counter = 3;
            }
            _ => {
                rgb_pins[pwm_schedule_us[2].0].set_high().unwrap();
                LED_TIMER.with_lock(|timer| {
                    timer.reset_event();
                    timer.start(1_000_000 - pwm_schedule_us[2].1);
                });
            }
        }
    }

    pub fn reset_frame(&mut self) {
        pin_counter = 0;
        match pwm_next_schedule_us {
            Some(s) => {
                pwm_schedule_us = s;
            }
            _ => (),
        }
    }
}
