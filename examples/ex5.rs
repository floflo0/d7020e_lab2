// ex5.rs
//
// cargo embed --example ex5
//
// Or alternatively using the `probe-rs-debug` vscode extension.
// See lab1 for more information on debug setup.
//
// (Not so much) low power, as depending on the core being clocked.
// As WFI will stop the `Core` clock SysTick won't work after power toggling (SW8).
//
// When an active debug session is running the debugger configures
// the MCU not to go into deeper sleep (it will just stop the PC).
//
// So in effect the best you can expect is some 2.5 mA or so.
// (I.e. the `Core` clock running.)

#![no_main]
#![no_std]

use {
    cortex_m::asm,
    embedded_hal::digital::v2::OutputPin,
    hal::gpio::{p0::P0_13, Level, Output, PushPull},
    nrf52840_hal as hal,
    // fugit::*,
    panic_halt as _,
    rtt_target::{rprintln, rtt_init_print},
    systick_monotonic::*,
};

// P0.13, connected to LED1 on nRF52840 DK
type LED1 = P0_13<Output<PushPull>>;

#[rtic::app(device = nrf52840_hal::pac, dispatchers= [TIMER0, TIMER1])]
mod app {

    use super::*;
    const TIMER_HZ: u32 = 4; // 100 Hz / 10 ms granularity

    #[monotonic(binds = SysTick, default = true)]
    type MyMono = Systick<TIMER_HZ>;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        led1: LED1,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local, init::Monotonics) {
        rtt_init_print!();
        rprintln!("init");

        // Initialize the monotonic (core at 64 MHz)
        let mut mono = Systick::new(cx.core.SYST, 64_000_000);
        let port0 = hal::gpio::p0::Parts::new(cx.device.P0);

        // LED
        let led1 = port0.p0_13.into_push_pull_output(Level::Low);

        // Initiate periodic process
        foo::spawn_after(1.secs(), mono.now()).unwrap();

        (Shared {}, Local { led1 }, init::Monotonics(mono))
    }

    #[idle]
    fn idle(_cx: idle::Context) -> ! {
        rprintln!("idle");
        loop {
            // Puts the device into sleep.
            // However Systick requires the core clock of the MCU to be active
            // Thus we will get about 1.5mA
            asm::wfi();
            rprintln!("wake");
        }
    }

    // Drift free periodic task
    #[task(local = [cnt: u32 = 0, led1 ])]
    fn foo(cx: foo::Context, instant: fugit::TimerInstantU64<TIMER_HZ>) {
        rprintln!("foo #{:?}", cx.local.cnt);
        if *cx.local.cnt % 2 == 0 {
            let _ = cx.local.led1.set_high();
        } else {
            let _ = cx.local.led1.set_low();
        }

        *cx.local.cnt += 1;

        // Spawn a new message with 100 ms offset to spawned time
        let next_instant = instant + 1.secs();
        foo::spawn_at(next_instant, next_instant).unwrap();
    }
}
