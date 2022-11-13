// ex4.rs
//
// cargo embed --examples ex4
//
// Low power

#![no_std]
#![no_main]

use {cortex_m::asm, hal::pac, nrf52840_hal as hal, panic_halt as _};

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
        let power = cx.device.POWER;
        power.tasks_lowpwr.write(|w| w.tasks_lowpwr().set_bit());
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
