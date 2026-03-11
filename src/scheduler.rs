use crate::hsv;
use crate::LED_TIMER;

use embedded_hal::{
    digital::OutputPin,
};
use microbit::{
    hal:: {
        timer::Timer,
        gpio::{self, Output, PushPull},
        pac::{self, interrupt},
    },
};

pub struct PwmSchedule {
    pub pin_counter: usize,
    pub tick_counter: u32,
    pub pwm_schedule_us: [(usize, u32); 3],
    //pub pwm_next_schedule_us: Option<[(usize, u32); 3]>,
    pub pwm_next_schedule_us: [(usize, u32); 3],
    pub rgb_pins: [gpio::Pin<Output<PushPull>>; 3],
    pub led_timer: Timer<pac::TIMER1>,
}

impl PwmSchedule {
    pub fn new<T>(rgb_pins: [gpio::Pin<T>; 3], led_timer: Timer<pac::TIMER1>) -> Self {
        //LED_TIMER.init(self.led_timer);
        todo!()
    }

    pub fn create_schedule(&mut self, rgb: &hsv::Rgb) {
        let r_interrupt_us = (rgb.r * 10000.0) as u32;
        let g_interrupt_us = (rgb.g * 10000.0) as u32;
        let b_interrupt_us = (rgb.b * 10000.0) as u32;
        let r_schedule: (usize, u32) = (0, r_interrupt_us);
        let g_schedule: (usize, u32) = (1, g_interrupt_us);
        let b_schedule: (usize, u32) = (2, b_interrupt_us);

        if r_interrupt_us > g_interrupt_us && g_interrupt_us > b_interrupt_us {
            self.pwm_next_schedule_us[2] = r_schedule;
            self.pwm_next_schedule_us[1] = g_schedule;
            self.pwm_next_schedule_us[0] = b_schedule;
        } else if r_interrupt_us > b_interrupt_us && b_interrupt_us > g_interrupt_us {
            self.pwm_next_schedule_us[2] = r_schedule;
            self.pwm_next_schedule_us[1] = b_schedule;
            self.pwm_next_schedule_us[0] = g_schedule;
        } else if g_interrupt_us > r_interrupt_us && r_interrupt_us > b_interrupt_us {
            self.pwm_next_schedule_us[2] = g_schedule;
            self.pwm_next_schedule_us[1] = r_schedule;
            self.pwm_next_schedule_us[0] = b_schedule;
        } else if g_interrupt_us > b_interrupt_us && b_interrupt_us > r_interrupt_us {
            self.pwm_next_schedule_us[2] = g_schedule;
            self.pwm_next_schedule_us[1] = b_schedule;
            self.pwm_next_schedule_us[0] = r_schedule;
        } else if b_interrupt_us > r_interrupt_us && r_interrupt_us > g_interrupt_us {
            self.pwm_next_schedule_us[2] = b_schedule;
            self.pwm_next_schedule_us[1] = r_schedule;
            self.pwm_next_schedule_us[0] = g_schedule;
        } else if b_interrupt_us > g_interrupt_us && g_interrupt_us > r_interrupt_us {
            self.pwm_next_schedule_us[2] = b_schedule;
            self.pwm_next_schedule_us[1] = g_schedule;
            self.pwm_next_schedule_us[0] = r_schedule;
        } else {
            self.pwm_next_schedule_us[2] = r_schedule;
            self.pwm_next_schedule_us[1] = g_schedule;
            self.pwm_next_schedule_us[0] = b_schedule;
        }
    }

    pub fn take_step(&mut self) {
        let VAL: Timer<pac::TIMER1> = self.led_timer;
        match self.pin_counter {
            0 => {
                self.rgb_pins[0].set_low().unwrap();
                self.rgb_pins[1].set_low().unwrap();
                self.rgb_pins[2].set_low().unwrap();

                LED_TIMER.with_lock(|VAL| {
                    self.led_timer.reset_event();
                    self.led_timer.start(self.pwm_schedule_us[0].1);
                });
                self.pin_counter = 1;
            }
            1 => {
                self.rgb_pins[self.pwm_schedule_us[0].0].set_high().unwrap();
                LED_TIMER.with_lock(|VAL| {
                    self.led_timer.reset_event();
                    self.led_timer.start(self.pwm_schedule_us[1].1 - self.pwm_schedule_us[0].1);
                });
                self.pin_counter = 2;
            }
            2 => {
                self.rgb_pins[self.pwm_schedule_us[1].0].set_high().unwrap();
                LED_TIMER.with_lock(|VAL| {
                    self.led_timer.reset_event();
                    self.led_timer.start(self.pwm_schedule_us[2].1 - self.pwm_schedule_us[1].1);
                });
                self.pin_counter = 3;
            }
            _ => {
                self.rgb_pins[self.pwm_schedule_us[2].0].set_high().unwrap();
                LED_TIMER.with_lock(|VAL| {
                    self.led_timer.reset_event();
                    self.led_timer.start(1_000_000 - self.pwm_schedule_us[2].1);
                });
                self.reset_frame();
            }
        }
    }

    pub fn reset_frame(&mut self) {
        self.pin_counter = 0;
        self.pwm_schedule_us = self.pwm_next_schedule_us;
        /*match self.pwm_next_schedule_us {
            Some(s) => {
                self.pwm_schedule_us = s;
            }
            _ => (),
        }*/
    }
}
