// ex2.rs
//
// cargo embed --example ex2
//
// Or alternatively using the `probe-rs-debug` vscode extension.
// See lab1 for more information on debug setup.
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
        shared: u64, // non atomic data-structure
        #[lock_free]
        shared_lock_free: u64, // non atomic data-structure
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

        // tasks with the same priority will be executed in order based
        // the vector table index
        rtic::pend(pac::Interrupt::TIMER3); // already queued

        (
            Shared {
                shared: 0,
                shared_lock_free: 0,
            },
            Local { t1_data: 41 },
            init::Monotonics(),
        )
    }
    // after init is executed, interrupts are enabled by RTIC

    // the idle task is given access to the shared data
    #[idle(shared = [shared])]
    fn idle(mut cx: idle::Context) -> ! {
        cx.shared.shared.lock(|data| {
            // you well get a (mutable) reference to data inside lock
            rprintln!("idle, data = {:?}", data);
        });

        // we can pend tasks (interrupts) also from anywhere
        rtic::pend(pac::Interrupt::TIMER2);

        #[allow(clippy::empty_loop)]
        loop {}
    }

    // Hardware task bound to interrupt TIMER1
    // priority is set to 1 by default
    // the t1 task is given access to the shared data
    // the t1 task is given exclusive access to the local t_data
    // being initialized in init
    #[task(binds = TIMER1, shared = [shared], local = [t1_data])]
    fn t1(mut cx: t1::Context) {
        cx.shared.shared.lock(|data| {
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

    // Hardware task bound to interrupt TIMER2
    // priority is set to 2
    // the t2 task is given access to the shared_lock_free data
    // t2 defines a local resource initialized locally
    #[task(binds = TIMER2, priority = 2, shared = [shared_lock_free], local = [ state: u32 = 1335 ])]
    fn t2(cx: t2::Context) {
        // we can exclusively access shared lock free resources
        let lock_free = cx.shared.shared_lock_free;
        *lock_free += 2;
        rprintln!("t2, lock_free = {:?}", lock_free);

        // we can exclusively access task-local resources
        let state = cx.local.state;
        *state += 2;
        rprintln!("t2, state = {:?}", state);
    }

    // Hardware task bound to interrupt TIMER2
    // priority is set to 2
    // the t2 task is given access to the shared_lock_free data
    #[task(binds = TIMER3, priority = 2, shared = [shared_lock_free], local = [ state: u32 = 1335 ])]
    fn t3(cx: t3::Context) {
        // we can exclusively access shared lock free resources
        let lock_free = cx.shared.shared_lock_free;
        *lock_free += 3;
        rprintln!("t3, lock_free = {:?}", lock_free);

        // we can exclusively access task-local resources
        let state = cx.local.state;
        *state += 3;
        rprintln!("t3, state = {:?}", state);
    }
}
