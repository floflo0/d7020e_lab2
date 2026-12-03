#![no_std]
#![no_main]

use {
    core::{default::Default, sync::atomic::AtomicBool},
    esb::{
        consts::*, irq::StatePRX, Addresses, BBBuffer, ConfigBuilder, ConstBBBuffer, Error, EsbApp,
        EsbBuffer, EsbHeader, EsbIrq, IrqTimer,
    },
    hal::pac::{TIMER0, TIMER2},
    nrf52840_hal as hal,
    // panic_halt as _,
    panic_rtt_target as _,
    d7020e_lab2::mono::MonoTimer,
    rtt_target::{rprintln, rtt_init_print},
};

const MAX_PAYLOAD_SIZE: u8 = 64;
const MSG: &str = "Hello back from PRX";
const MAX_MSG_LENGTH: usize = 32;

#[derive(serde::Serialize, serde::Deserialize)]
struct Message {
    packet_number: u32,
    message_length: u32,
    message: [u8; MAX_MSG_LENGTH],
}

impl Message {
    fn new(packet_number: u32, message: &str) -> Self {
        let message_bytes = message.as_bytes();
        assert!(
            message_bytes.len() <= MAX_MSG_LENGTH,
            "message is too long: maximum is {} bytes",
            MAX_MSG_LENGTH
        );

        let mut message_buffer = [0; MAX_MSG_LENGTH];
        message_buffer[..message_bytes.len()].copy_from_slice(message_bytes);

        Self {
            packet_number,
            message_length: message_bytes.len() as u32,
            message: message_buffer,
        }
    }
}

#[rtic::app(device = nrf52840_hal::pac, dispatchers = [TIMER1])]
mod app {
    use cortex_m::asm;

use super::*;

    #[monotonic(binds = TIMER2, default = true)]
    type MyMono = MonoTimer<TIMER2>;

    #[shared]
    struct Shared {}

    #[local]
    struct Local {
        esb_app: EsbApp<U1024, U1024>,
        esb_irq: EsbIrq<U1024, U1024, TIMER0, StatePRX>,
        esb_timer: IrqTimer<TIMER0>,
        esb_header: EsbHeader,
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
            .maximum_transmit_attempts(1)
            .max_payload_size(MAX_PAYLOAD_SIZE)
            .check()
            .unwrap();
        let (esb_app, esb_irq, esb_timer) = BUFFER
            .try_split(cx.device.TIMER0, cx.device.RADIO, addresses, config)
            .unwrap();

        let mut esb_irq = esb_irq.into_prx();
        esb_irq.start_receiving().unwrap();

        let esb_header = EsbHeader::build()
            .max_payload(MAX_PAYLOAD_SIZE)
            .pid(0)
            .pipe(0)
            .no_ack(false)
            .check()
            .unwrap();

        (
            Shared {},
            Local {
                esb_app,
                esb_irq,
                esb_timer,
                esb_header,
            },
            init::Monotonics(mono),
        )
    }

    #[idle()]
    fn idle(_cx: idle::Context) -> ! {
        loop {
            asm::wfi();
        }
    }

    #[task(binds = RADIO, local = [esb_irq], priority = 3)]
    fn radio(cx: radio::Context) {
        match cx.local.esb_irq.radio_interrupt() {
            Err(Error::MaximumAttempts) => {}
            Err(e) => panic!("Found error {:?}", e),
            Ok(state) => {
                rprintln!("{:?}", state);
                receive::spawn().ok();
            }
        }
    }

    #[task(binds = TIMER0, local = [esb_timer], priority = 3)]
    fn timer0(cx: timer0::Context) {
        cx.local.esb_timer.timer_interrupt();
    }

    #[task(local = [esb_app, esb_header], priority = 1)]
    fn receive(cx: receive::Context) {
        if let Some(packet) = cx.local.esb_app.read_packet() {
            let (message, _) = ssmarshal::deserialize::<Message>(&packet[..]).unwrap();
            let text = core::str::from_utf8(&message.message[..message.message_length as usize]).unwrap();
            rprintln!("Received packet {}: {}", message.packet_number, text);
            packet.release();

            // Respond in the next transfer
            let response_message = Message::new(message.packet_number, MSG);
            let mut response = cx.local.esb_app.grant_packet(*cx.local.esb_header).unwrap();
            let length = ssmarshal::serialize(&mut response[..], &response_message).unwrap();
            response.commit(length);
        }
    }
}
