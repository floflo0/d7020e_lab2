// ex2.rs
//
// cargo embed --examples ex2
//
// This example shows how data can be shared
// between tasks in the RTIC system and how
// task-local data can be initialized and
// exclusively access by the corresponding task.

#![no_std]
#![no_main]

use {
    hal::pac,
    nrf52840_hal as hal, panic_halt as _,
    rtt_target::{rprintln, rtt_init_print},
};

#[rtic::app(device = nrf52840_hal::pac)]
mod app {
    use super::*;

    #[shared]
    struct Shared {
        data: u64, // non atomic data-structure
    }

    #[local]
    struct Local {
        t1_data: u32,
    }

    // init runs with interrupts disabled
    #[init]
    fn init(_cx: init::Context) -> (Shared, Local, init::Monotonics) {
        rtt_init_print!();
        rprintln!("init");

        // you can pend a hardware task (bound to interrupt) from init, however
        // it will be scheduled until init is done (but before idle)
        rtic::pend(pac::Interrupt::TIMER1);

        // this task will be executed first since it has higher priority
        rtic::pend(pac::Interrupt::TIMER2);
        // internally the NVIC keeps a 1-sized queue, so beware its saturating
        rtic::pend(pac::Interrupt::TIMER2); // already queued

        (
            Shared { data: 0 },
            Local { t1_data: 41 },
            init::Monotonics(),
        )
    }
    // after init is executed, interrupts are enabled by RTIC

    // the idle task is given access to the shared data
    #[idle(shared = [data])]
    fn idle(mut cx: idle::Context) -> ! {
        cx.shared.data.lock(|data| {
            // you well get a (mutable) reference to data inside lock
            rprintln!("idle, data = {:?}", data);
        });

        // we can pend tasks (interrupts) also from anywhere
        rtic::pend(pac::Interrupt::TIMER2);

        loop {}
    }

    // Hardware task bound to interrupt TIMER0
    // priority is set to 1 by default
    // the t1 task is given access to the shared data
    // the t1 task is given exclusive access to the local t_data
    #[task(binds = TIMER1, shared = [data], local = [t1_data])]
    fn t1(mut cx: t1::Context) {
        cx.shared.data.lock(|data| {
            // you well get a (mutable) reference to data inside lock
            // let's change the data value
            *data = *data + 1;
            rprintln!("t1, data  = {:?}", data);
        });

        // we can exclusively access task-local resources
        let t1_data = cx.local.t1_data;
        *t1_data = *t1_data + 1;
        rprintln!("t2, t1_data = {:?}", t1_data);
    }

    // Hardware task bound to interrupt TIMER0
    // priority is set to 2
    // the t2 task is given access to the shared data
    #[task(binds = TIMER2, priority = 2, shared = [data], local = [ state: u32 = 1335 ])]
    fn t2(mut cx: t2::Context) {
        cx.shared.data.lock(|data| {
            // you well get a (mutable) reference to data inside lock
            // let's change the data value
            *data = *data + 2;
            rprintln!("t2, data = {:?}", data);
        });

        // we can exclusively access task-local resources
        let state = cx.local.state;
        *state = *state + 1;
        rprintln!("t2, state = {:?}", state);
    }
}
