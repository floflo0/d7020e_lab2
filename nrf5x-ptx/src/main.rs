#![no_std]
#![no_main]

use {
    core::{default::Default, sync::atomic::AtomicBool},
    esb::{
        consts::*, irq::StatePTX, Addresses, BBBuffer, ConfigBuilder, ConstBBBuffer, Error, EsbApp,
        EsbBuffer, EsbHeader, EsbIrq, IrqTimer,
    },
    hal::pac::{TIMER0, TIMER2},
    nrf52840_hal as hal, panic_halt as _,
    rtt_target::{rprintln, rtt_init_print},
};

const MAX_PAYLOAD_SIZE: u8 = 64;
const MSG: &'static str = "Hello from PTX";
const MSG_LENGTH: usize = 20;
const TX_INTERVAL_MS: u32 = 1_000;

#[derive(serde::Serialize, serde::Deserialize)]
struct Message {
    packet_number: u32,
    message: [u8; MSG_LENGTH],
}

#[rtic::app(device = nrf52840_hal::pac, dispatchers = [TIMER1])]
mod app {
    use super::*;
    use d7020e_lab2::mono::{ExtU32, MonoTimer};

    #[monotonic(binds = TIMER2, default = true)]
    type TxClock = MonoTimer<TIMER2>;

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

        static BUFFER: EsbBuffer<U1024, U1024> = EsbBuffer {
            app_to_radio_buf: BBBuffer(ConstBBBuffer::new()),
            radio_to_app_buf: BBBuffer(ConstBBBuffer::new()),
            timer_flag: AtomicBool::new(false),
        };
        let addresses = Addresses::default();
        let config = ConfigBuilder::default()
            // A 24-byte ACK takes about 134 µs on air, including framing.
            .wait_for_ack_timeout(200)
            .maximum_transmit_attempts(0)
            .max_payload_size(MAX_PAYLOAD_SIZE)
            .check()
            .unwrap();
        let (esb_app, esb_irq, esb_timer) = BUFFER
            .try_split(cx.device.TIMER0, cx.device.RADIO, addresses, config)
            .unwrap();

        transmit::spawn().unwrap();

        (
            Shared {},
            Local {
                esb_app,
                esb_irq: esb_irq.into_ptx(),
                esb_timer,
                //   serial,
            },
            init::Monotonics(MonoTimer::new(cx.device.TIMER2)),
        )
    }

    #[idle]
    fn idle(_: idle::Context) -> ! {
        loop {
            #[cfg(not(feature = "spin-idle"))]
            cortex_m::asm::wfi();
        }
    }

    #[task(priority = 2, local = [esb_app, ct_tx: usize = 0, ct_rx: usize = 0, ct_err: usize = 0, received_ack: bool = false])]
    fn transmit(cx: transmit::Context) {
        const MESSAGE_SIZE: usize = core::mem::size_of::<u32>() + MSG_LENGTH;
        let transmit::LocalResources {
            esb_app,
            ct_tx,
            ct_rx,
            ct_err,
            received_ack,
            ..
        } = cx.local;

        transmit::spawn_after(TX_INTERVAL_MS.millis()).unwrap();

        // Did we receive any packet ?
        if let Some(response) = esb_app.read_packet() {
            if !*received_ack && response.is_empty() {
                rprintln!("First ACK received with no payload");
            } else if response.len() != MESSAGE_SIZE {
                *ct_err += 1;
                rprintln!("Unexpected ACK length after #{}: {}", ct_tx, response.len());
            } else {
                match ssmarshal::deserialize::<Message>(&response[..]) {
                    Ok((message, _))
                        if *ct_tx > 1 && message.packet_number == (*ct_tx - 1) as u32 =>
                    {
                        *ct_rx += 1;
                        let text = core::str::from_utf8(&message.message)
                            .unwrap_or("<invalid UTF-8>")
                            .trim_end_matches('\0');
                        let rssi = response.get_header().rssi();
                        rprintln!(
                            "Verified reply #{}: {} | tx: {}, rx: {}, err: {}, rssi: {}",
                            message.packet_number,
                            text,
                            ct_tx,
                            ct_rx,
                            ct_err,
                            rssi,
                        );
                    }
                    Ok((message, _)) => {
                        *ct_err += 1;
                        rprintln!(
                            "Wrong reply after #{}: got #{}",
                            ct_tx,
                            message.packet_number
                        );
                    }
                    Err(_) => {
                        *ct_err += 1;
                        rprintln!("Could not decode ACK after #{}", ct_tx);
                    }
                }
            }

            response.release();
            *received_ack = true;
        } else if *ct_tx != 0 {
            rprintln!("--- Ack not received {}", ct_err);
            *ct_err += 1;
        }

        let esb_header = EsbHeader::build()
            .max_payload(MAX_PAYLOAD_SIZE)
            .pid(*ct_tx as u8 & 3)
            .pipe(0)
            .no_ack(false)
            .check()
            .unwrap();
        *ct_tx += 1;
        let mut packet = esb_app.grant_packet(esb_header).unwrap();
        let mut message_bytes = [0; MSG_LENGTH];
        message_bytes[..MSG.len()].copy_from_slice(MSG.as_bytes());
        let message = Message {
            packet_number: *ct_tx as u32,
            message: message_bytes,
        };
        let length = ssmarshal::serialize(&mut packet[..], &message).unwrap();
        packet.commit(length);
        esb_app.start_tx();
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
}
