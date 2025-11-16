// ex4.rs
//
// cargo embed --example ex4
//
// Or alternatively using the `probe-rs-debug` vscode extension.
// See lab1 for more information on debug setup.
//
// Low power, by `wfi` (wait for interrupt)
// Notice, to accurately measure power consumption you need to power cycle (use the power switch)
// the MCU to get it out from "debug mode".

#![no_std]
#![no_main]

use {
    cortex_m::asm,
    embedded_hal::digital::OutputPin,
    hal::gpio::Level,
    nrf52840_hal as hal, panic_halt as _,
    rtt_target::{rprintln, rtt_init_print},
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
        rtt_init_print!();
        rprintln!("init");
        let port0 = hal::gpio::p0::Parts::new(cx.device.P0);
        let mut led1 = port0.p0_13.into_push_pull_output(Level::Low);

        // Blinks led 10 times, then goes to sleep forever
        for _ in 0..10 {
            let _ = led1.set_low();
            asm::delay(1_000_000);
            let _ = led1.set_high();
            asm::delay(1_000_000);
        }

        (Shared {}, Local {}, init::Monotonics())
    }
    // after init is executed, interrupts are enabled by RTIC

    #[idle()]
    fn idle(_cx: idle::Context) -> ! {
        #[allow(clippy::empty_loop)]
        loop {
            // Without sleep you should see about 7-8mA on average
            asm::wfi() // with sleep you should get down to about 1.5mA
                       // after power cycling you should get about 3uA in WFI sleep
        }
    }
}
