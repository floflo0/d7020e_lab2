#![no_std]
#![no_main]

use {
    core::{default::Default, sync::atomic::AtomicBool},
    esb::{
        consts::*, irq::StatePRX, Addresses, BBBuffer, ConfigBuilder, ConstBBBuffer, Error, EsbApp,
        EsbBuffer, EsbHeader, EsbIrq, IrqTimer,
    },
    hal::pac::TIMER0,
    nrf52840_hal as hal, panic_halt as _,
    rtt_target::{rprintln, rtt_init_print},
};

const MAX_PAYLOAD_SIZE: u8 = 64;
const MSG: &'static str = "Hello back from PRX";
const MSG_LENGTH: usize = 20;

#[derive(serde::Deserialize, serde::Serialize)]
struct Message {
    packet_number: u32,
    message: [u8; MSG_LENGTH],
}

#[rtic::app(device = nrf52840_hal::pac, dispatchers = [TIMER1])]
mod app {
    use super::*;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        esb_app: EsbApp<U1024, U1024>,
        esb_irq: EsbIrq<U1024, U1024, TIMER0, StatePRX>,
        esb_timer: IrqTimer<TIMER0>,
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local, init::Monotonics) {
        let _clocks = hal::clocks::Clocks::new(cx.device.CLOCK).enable_ext_hfosc();

        rtt_init_print!();
        rprintln!("init");

        static BUFFER: EsbBuffer<U1024, U1024> = EsbBuffer {
            app_to_radio_buf: BBBuffer(ConstBBBuffer::new()),
            radio_to_app_buf: BBBuffer(ConstBBBuffer::new()),
            timer_flag: AtomicBool::new(false),
        };
        let addresses = Addresses::default();
        let config = ConfigBuilder::default()
            .maximum_transmit_attempts(1)
            .max_payload_size(MAX_PAYLOAD_SIZE)
            .check()
            .unwrap();
        let (mut esb_app, esb_irq, esb_timer) = BUFFER
            .try_split(cx.device.TIMER0, cx.device.RADIO, addresses, config)
            .unwrap();

        // Queue the first empty ACK in the RAM-backed ESB buffer before listening.
        let empty_ack = EsbHeader::new(0, 0, 0, false).unwrap();
        esb_app.grant_packet(empty_ack).unwrap().commit(0);

        let mut esb_irq = esb_irq.into_prx();
        esb_irq.start_receiving().unwrap();

        (
            Shared {},
            Local {
                esb_app,
                esb_irq,
                esb_timer,
            },
            init::Monotonics(),
        )
    }

    #[idle]
    fn idle(_: idle::Context) -> ! {
        loop {
            cortex_m::asm::wfi();
        }
    }

    #[task(priority = 2, local = [esb_app])]
    fn receive(cx: receive::Context) {
        const MESSAGE_SIZE: usize = core::mem::size_of::<u32>() + MSG_LENGTH;
        let esb_header = EsbHeader::build()
            .max_payload(MAX_PAYLOAD_SIZE)
            .pid(0)
            .pipe(0)
            .no_ack(false)
            .check()
            .unwrap();
        while let Some(packet) = cx.local.esb_app.read_packet() {
            let needs_ack = !packet.no_ack();
            let message = if packet.len() == MESSAGE_SIZE {
                ssmarshal::deserialize::<Message>(&packet[..])
                    .ok()
                    .map(|(message, _)| message)
            } else {
                None
            };
            packet.release();

            let request = message.as_ref().and_then(|message| {
                let text = core::str::from_utf8(&message.message).ok()?;
                Some((message.packet_number, text.trim_end_matches('\0')))
            });

            if needs_ack {
                // ESB has selected the current ACK. A malformed request gets an empty next ACK.
                let mut response = cx.local.esb_app.grant_packet(esb_header).unwrap();
                let length = if let Some((packet_number, _)) = request {
                    let mut reply = Message {
                        packet_number,
                        message: [0; MSG_LENGTH],
                    };
                    reply.message[..MSG.len()].copy_from_slice(MSG.as_bytes());
                    ssmarshal::serialize(&mut response[..], &reply).unwrap()
                } else {
                    0
                };
                response.commit(length);
            }

            if let Some((packet_number, text)) = request {
                rprintln!("Received packet {}: {}", packet_number, text);
            }
        }
    }

    #[task(binds = RADIO, local = [esb_irq], priority = 3)]
    fn radio(cx: radio::Context) {
        match cx.local.esb_irq.radio_interrupt() {
            Err(Error::MaximumAttempts) => {}
            Err(e) => panic!("Found error {:?}", e),
            Ok(state) => {
                if state == StatePRX::Receiver {
                    // A pending receive task will drain all queued packets.
                    let _ = receive::spawn();
                }
                rprintln!("{:?}", state);
            }
        }
    }

    #[task(binds = TIMER0, local = [esb_timer], priority = 3)]
    fn timer0(cx: timer0::Context) {
        cx.local.esb_timer.timer_interrupt();
    }
}
