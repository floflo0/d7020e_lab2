// ex6.rs
//
// cargo embed --example ex6
//
// Or alternatively using the `probe-rs-debug` vscode extension.
// See lab1 for more information on debug setup.
//
// This example uses the nRF TIMER0 to implement the `Monotonic` trait.
//
// You should see a power consumption of some 1.5mA in idle
// as the deep sleep is not entered.
//
// After power cycling, the idle power should be reduced to some 400uA.
//
// Even further reductions might be possible by lowering the clock
// frequency and/or using the built in RTC timer. However, anything
// below 1mA is sufficient to showcase low power operation.

#![no_main]
#![no_std]

use panic_halt as _;
#[rtic::app(device = nrf52840_hal::pac, dispatchers = [UARTE1])]
mod app {
    use cortex_m::asm;
    use d7020e_lab2::mono::{ExtU32, MonoTimer};
    use embedded_hal::digital::{OutputPin, StatefulOutputPin};
    use nrf52840_hal::{
        gpio::{p0::Parts, Level, Output, Pin, PushPull},
        pac::TIMER0,
    };
    use rtt_target::{rprintln, rtt_init_print};

    #[monotonic(binds = TIMER0, default = true)]
    type MyMono = MonoTimer<TIMER0>;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led: Pin<Output<PushPull>>,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local, init::Monotonics) {
        rtt_init_print!();
        rprintln!("init");

        let mono = MonoTimer::new(cx.device.TIMER0);
        let p0 = Parts::new(cx.device.P0);
        let led = p0.p0_13.into_push_pull_output(Level::High).degrade();

        blink::spawn().ok();
        (Shared {}, Local { led }, init::Monotonics(mono))
    }

    #[idle]
    fn idle(_: idle::Context) -> ! {
        rprintln!("idle");
        loop {
            asm::wfi();
        }
    }

    // Periodic task, with slight accumulated drift (compare to ex5)
    #[task(local = [led])]
    fn blink(ctx: blink::Context) {
        rprintln!("Blink!");
        let led = ctx.local.led;
        if led.is_set_low().unwrap() {
            led.set_high().ok();
        } else {
            led.set_low().ok();
        }
        // spawn after current time + 1 second
        blink::spawn_after(1.secs()).ok();
    }
}
