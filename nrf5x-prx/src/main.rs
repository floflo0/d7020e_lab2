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

#[rtic::app(device = nrf52840_hal::pac)]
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
        let (esb_app, esb_irq, esb_timer) = BUFFER
            .try_split(cx.device.TIMER0, cx.device.RADIO, addresses, config)
            .unwrap();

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

    #[idle(local = [esb_app])]
    fn idle(cx: idle::Context) -> ! {
        let esb_header = EsbHeader::build()
            .max_payload(MAX_PAYLOAD_SIZE)
            .pid(0)
            .pipe(0)
            .no_ack(false)
            .check()
            .unwrap();
        loop {
            // Did we receive any packet ?
            if let Some(packet) = cx.local.esb_app.read_packet() {
                let (message, _) = ssmarshal::deserialize::<Message>(&packet[..]).unwrap();
                let text = core::str::from_utf8(&message.message)
                    .unwrap()
                    .trim_end_matches('\0');
                rprintln!("Received packet {}: {}", message.packet_number, text);
                packet.release();

                // Respond in the next transfer

                let mut response = cx.local.esb_app.grant_packet(esb_header).unwrap();
                let mut response_message = Message {
                    packet_number: message.packet_number,
                    message: [0; MSG_LENGTH],
                };
                response_message.message.copy_from_slice(MSG.as_bytes());
                let length = ssmarshal::serialize(&mut response[..], &response_message).unwrap();
                response.commit(length);
            }
        }
    }

    #[task(binds = RADIO, local = [esb_irq], priority = 3)]
    fn radio(cx: radio::Context) {
        match cx.local.esb_irq.radio_interrupt() {
            Err(Error::MaximumAttempts) => {}
            Err(e) => panic!("Found error {:?}", e),
            Ok(state) => {
                rprintln!("{:?}", state)
            }
        }
    }

    #[task(binds = TIMER0, local = [esb_timer], priority = 3)]
    fn timer0(cx: timer0::Context) {
        cx.local.esb_timer.timer_interrupt();
    }
}
