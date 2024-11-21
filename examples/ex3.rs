// ex3.rs
//
// cargo embed --example ex3
//
// Or alternatively using the `probe-rs-debug` vscode extension.
// See lab1 for more information on debug setup.
//
// This example shows how software tasks can be
// defined and enqueued (spawned) for execution.

#![no_std]
#![no_main]

use {
    panic_halt as _,
    rtt_target::{rprintln, rtt_init_print},
};

#[rtic::app(device = nrf52840_hal::pac, dispatchers= [TIMER0, TIMER1])]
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

        // enqueue the software task t1
        t1::spawn().unwrap();

        // enqueue the software task t2 with argument 1
        t2::spawn(1).unwrap();

        // enqueue the software task t2 with argument 2
        // t2 has a queue capacity set to 2, so it's ok
        t2::spawn(2).unwrap();

        // Should fail if not capacity increased
        // t2::spawn(3).unwrap(); // Spawn #3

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

        // enqueue the software task t2 with argument 3
        t2::spawn(3).unwrap();

        #[allow(clippy::empty_loop)]
        loop {}
    }

    // software task t1
    #[task(shared = [data], local = [t1_data])]
    fn t1(mut cx: t1::Context) {
        cx.shared.data.lock(|data| {
            // you well get a (mutable) reference to data inside lock
            // let's change the data value
            *data += 1;
            rprintln!("t1, data  = {:?}", data);
        });

        // we can exclusively access task-local resources
        let t1_data = cx.local.t1_data;
        *t1_data += 1;
        rprintln!("t2, t1_data = {:?}", t1_data);
    }

    // software task t2
    #[task( priority = 2, shared = [data], local = [ state: u32 = 1335 ], capacity = 2)]
    fn t2(mut cx: t2::Context, arg: u32) {
        rprintln!("t2, arg = {:?}", arg);
        cx.shared.data.lock(|data| {
            // you well get a (mutable) reference to data inside lock
            // let's change the data value
            *data += 2;
            rprintln!("t2, data = {:?}", data);
        });

        // we can exclusively access task-local resources
        let state = cx.local.state;
        *state += 1;
        rprintln!("t2, state = {:?}", state);
    }
}
