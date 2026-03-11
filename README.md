# HSV interface on the micro::bit v2

## Description

![Prototyping breadboard](PHOTO.jpg)

This application runs a simple physical interface that shows the principles of the HSV color space in effect.
Pressing the buttons on the micro::bit's display will cycle between the H, S, and V attributes,
and rotating a potentiometer will change the value of that attribute. The resulting color
is displayed on an RGB LED.

## Build and run
- To build the application without flashing: `cargo build --release` from repo root
- To build the application and flash to the micro::bit: `cargo embed --release` from repo root

## Implementation details

Currently, the timing interrupt for each RGB pin is handled through a separate timer (`TIMER1`, `TIMER2`, and `TIMER3`). 
This functions mostly fine, but is inefficient. Additionally, the current implementation allows for only one PWM frame per display frame, which causes issues due to the short length of a PWM frame conflicting with button bouncing and other such issues.

## Attribution

All code in the `hsv.rs` module is due by [Bart Massey](https://github.com/pdx-cs-rust-embedded/hsv).
