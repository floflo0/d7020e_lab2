#![no_std]
#![no_main]

use {
    core::{
        default::Default,
        sync::atomic::{AtomicBool},
    },
    esb::{
        consts::*, irq::StatePTX, Addresses, BBBuffer, ConfigBuilder, ConstBBBuffer, Error, EsbApp,
        EsbBuffer, EsbHeader, EsbIrq, IrqTimer,
    },
    hal::pac::{TIMER0, TIMER2},
    nrf52840_hal as hal, panic_halt as _,
    d7020e_lab2::mono::{ExtU32, MonoTimer},
    rtt_target::{rprintln, rtt_init_print},
};

const MAX_PAYLOAD_SIZE: u8 = 64;
const MSG: &str = "Hello from PTX";
const MSG_LENGTH: usize = 14;

#[derive(serde::Serialize)]
struct Message {
    packet_number: u32,
    message: [u8; MSG_LENGTH],
}

#[rtic::app(device = nrf52840_hal::pac, dispatchers = [TIMER1])]
mod app {
    use super::*;

    #[monotonic(binds = TIMER2, default = true)]
    type MyMono = MonoTimer<TIMER2>;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        esb_app: EsbApp<U1024, U1024>,
        esb_irq: EsbIrq<U1024, U1024, TIMER0, StatePTX>,
        esb_timer: IrqTimer<TIMER0>,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local, init::Monotonics) {
        let _clocks = hal::clocks::Clocks::new(cx.device.CLOCK).enable_ext_hfosc();

        rtt_init_print!();
        rprintln!("init");

        let mono = MonoTimer::new(cx.device.TIMER2);

        static BUFFER: EsbBuffer<U1024, U1024> = EsbBuffer {
            app_to_radio_buf: BBBuffer(ConstBBBuffer::new()),
            radio_to_app_buf: BBBuffer(ConstBBBuffer::new()),
            timer_flag: AtomicBool::new(false),
        };
        let addresses = Addresses::default();
        let config = ConfigBuilder::default()
            .maximum_transmit_attempts(0)
            .max_payload_size(MAX_PAYLOAD_SIZE)
            .check()
            .unwrap();
        let (esb_app, esb_irq, esb_timer) = BUFFER
            .try_split(cx.device.TIMER0, cx.device.RADIO, addresses, config)
            .unwrap();

        transmit::spawn().ok();

        (
            Shared {},
            Local {
                esb_app,
                esb_irq: esb_irq.into_ptx(),
                esb_timer,
            },
            init::Monotonics(mono),
        )
    }

    #[idle()]
    fn idle(_cx: idle::Context) -> ! {
        loop {
            cortex_m::asm::wfi();
        }
    }

    #[task(binds = RADIO, local = [esb_irq], priority = 3)]
    fn radio(cx: radio::Context) {
        match cx.local.esb_irq.radio_interrupt() {
            Err(Error::MaximumAttempts) => {}
            Err(e) => panic!("Found error {:?}", e),
            Ok(state) => {
                rprintln!("{:?}", state);
            }
        }
    }

    #[task(binds = TIMER0, local = [esb_timer], priority = 3)]
    fn timer0(cx: timer0::Context) {
        cx.local.esb_timer.timer_interrupt();
    }

    #[task(shared = [], local = [pid: u8 = 0, ct_tx: usize = 0, ct_rx: usize = 0, ct_err: usize = 0, esb_app], priority = 1)]
    fn transmit(cx: transmit::Context) {
        rprintln!("transmit");
        let esb_header = EsbHeader::build()
            .max_payload(MAX_PAYLOAD_SIZE)
            .pid(*cx.local.pid)
            .pipe(0)
            .no_ack(false)
            .check()
            .unwrap();
        if *cx.local.pid == 3 {
            *cx.local.pid = 0;
        } else {
            *cx.local.pid += 1;
        }

        // Did we receive any packet ?
        if let Some(response) = cx.local.esb_app.read_packet() {
            *cx.local.ct_rx += 1;

            let text = core::str::from_utf8(&response[..]).unwrap();
            let rssi = response.get_header().rssi();
            rprintln!(
                "Payload: {} | Sending Hello | tx: {}, rx: {}, err: {}, rssi: {}",
                text,
                *cx.local.ct_tx,
                *cx.local.ct_rx,
                *cx.local.ct_err,
                rssi,
            );
            response.release();
        }

        *cx.local.ct_tx += 1;
        let mut packet = cx.local.esb_app.grant_packet(esb_header).unwrap();
        let message_bytes: [u8; MSG_LENGTH] = MSG.as_bytes().try_into().unwrap();
        let message = Message {
            packet_number: *cx.local.ct_tx as u32,
            message: message_bytes,
        };
        let length = ssmarshal::serialize(&mut packet[..], &message).unwrap();
        packet.commit(length);
        cx.local.esb_app.start_tx();

        transmit::spawn_after(1.secs()).ok();
    }
}
