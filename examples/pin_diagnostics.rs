//! Shows the compiler errors for pins that can't serve a peripheral role.
//!
//! Builds as-is (valid pins). To see the errors, compile it with `wrong_pins` set,
//! which swaps in a wrong pin for each peripheral:
//!
//! ```text
//! cargo rustc --example pin_diagnostics --features stm32g031 --profile check -- --cfg wrong_pins
//! ```
#![allow(unexpected_cfgs)] // `wrong_pins` is set by hand, see above
#![deny(unsafe_code)]
#![no_main]
#![no_std]

use panic_halt as _;
use stm32g0xx_hal as hal;

use cortex_m_rt::entry;
use hal::i2c::Config;
use hal::prelude::*;
use hal::serial::FullConfig;
use hal::stm32;

#[allow(clippy::empty_loop)]
#[entry]
fn main() -> ! {
    let dp = stm32::Peripherals::take().expect("cannot take peripherals");
    let mut rcc = dp.RCC.constrain();
    let gpioa = dp.GPIOA.split(&mut rcc);
    let gpiob = dp.GPIOB.split(&mut rcc);

    // USART1: TX is PA9, RX is PA10. Wrong: TX and RX swapped.
    #[cfg(not(wrong_pins))]
    let usart_pins = (gpioa.pa9, gpioa.pa10);
    #[cfg(wrong_pins)]
    let usart_pins = (gpioa.pa10, gpioa.pa9);
    let _usart = dp
        .USART1
        .usart(usart_pins, FullConfig::default(), &mut rcc)
        .unwrap();

    // TIM1 channel 1 is PA8. Wrong: PA0, which is a TIM2 pin.
    let pwm = dp.TIM1.pwm(10.kHz(), &mut rcc);
    #[cfg(not(wrong_pins))]
    let _ch = pwm.bind_pin(gpioa.pa8);
    #[cfg(wrong_pins)]
    let _ch = pwm.bind_pin(gpioa.pa0);

    // I2C1 on PB7 (SDA) / PB6 (SCL), as open-drain outputs. Wrong: left in their
    // reset (analog) mode.
    #[cfg(not(wrong_pins))]
    let (sda, scl) = (
        gpiob.pb7.into_open_drain_output_in_state(PinState::High),
        gpiob.pb6.into_open_drain_output_in_state(PinState::High),
    );
    #[cfg(wrong_pins)]
    let (sda, scl) = (gpiob.pb7, gpiob.pb6);
    let _i2c = dp
        .I2C1
        .i2c(sda, scl, Config::with_timing(0x2020_151b), &mut rcc);

    loop {}
}
