// ex5.rs
//
// cargo embed --examples ex5

#![no_main]
#![no_std]

use {
    cortex_m::asm,
    embedded_hal::digital::v2::{InputPin, OutputPin},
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
    use hal::Timer;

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

        let systick = cx.core.SYST;

        let port0 = hal::gpio::p0::Parts::new(cx.device.P0);
        let mut led1 = port0.p0_13.into_push_pull_output(Level::Low);
        let reset = port0.p0_18.into_pullup_input();

        // Initialize the monotonic (core at 64 MHz)
        let mut mono = Systick::new(systick, 64_000_000);

        let power = cx.device.POWER;
        // power.systemoff.write(|w| w.systemoff().set_bit());

        foo::spawn_after(1.secs(), mono.now()).unwrap();

        (Shared {}, Local { led1 }, init::Monotonics(mono))
    }

    #[idle]
    fn idle(_cx: idle::Context) -> ! {
        rprintln!("idle");
        loop {
            asm::wfi();
            rprintln!("wake");
        }
    }

    #[task(local = [cnt: u32 = 0, led1 ])]
    fn foo(cx: foo::Context, instant: fugit::TimerInstantU64<TIMER_HZ>) {
        rprintln!("foo #{:?}", cx.local.cnt);
        if *cx.local.cnt % 2 == 0 {
            cx.local.led1.set_high();
        } else {
            cx.local.led1.set_low();
        }

        *cx.local.cnt += 1;

        // Spawn a new message with 100 ms offset to spawned time
        let next_instant = instant + 1.secs();
        foo::spawn_at(next_instant, next_instant).unwrap();
    }
}
