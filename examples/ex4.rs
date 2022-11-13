// ex4.rs
//
// cargo embed --examples ex4
//
// Low power

#![no_std]
#![no_main]

use {
    cortex_m::asm,
    embedded_hal::digital::v2::{InputPin, OutputPin},
    hal::gpio::{p0::P0_13, Level, Output, PushPull},
    hal::pac,
    nrf52840_hal as hal, panic_halt as _,
};

#[rtic::app(device = nrf52840_hal::pac)]
mod app {
    use super::*;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {}

    // init runs with interrupts disabled
    #[init]
    fn init(cx: init::Context) -> (Shared, Local, init::Monotonics) {
        // let power = cx.device.POWER;
        // power.tasks_lowpwr.write(|w| w.tasks_lowpwr().set_bit());
        let port0 = hal::gpio::p0::Parts::new(cx.device.P0);
        let mut led1 = port0.p0_13.into_push_pull_output(Level::Low);
        // for i in 0..10

        loop {
            led1.set_high();
            asm::delay(1000_000);
            led1.set_low();
            asm::delay(1000_000);
        }

        (Shared {}, Local {}, init::Monotonics())
    }
    // after init is executed, interrupts are enabled by RTIC

    #[idle()]
    fn idle(_cx: idle::Context) -> ! {
        loop {
            asm::wfi()
        }
    }
}
