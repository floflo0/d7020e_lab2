# Lab2

In this lab we will cover wireless communication, power profiling and low-power optimization.

---

## Resources

- [nRF52840 DK](https://www.nordicsemi.com/Products/Development-hardware/nrf52840-dk), dev-kit documentation.

- [Power-Profiler-Kit-2](https://www.nordicsemi.com/Products/Development-hardware/Power-Profiler-Kit-2), power profiler documentation.

- [nRF Connect for Desktop](https://www.nordicsemi.com/Products/Development-tools/nRF-Connect-for-desktop/Download#infotabs), install the "installer" and from there.

---

## Setup multiple probes

In this repository you find two workspace members:

- `nrf5x-prx`, the receiver.

- `nrf5x-ptx`, the sender. 

Each members is a cargo project containing an Embed.toml file.

In this file you find:

```toml
# USB vendor ID
# Uncomment if using multiple J-Link probes
# usb_vid = "1366"
# USB product ID
# Uncomment if using multiple J-Link probes
# usb_pid = "1051"
# Serial number, fill in your own if using multiple probes
# serial = "001050230903"
```

This allows you to simultaneously connect several dev-kits (with different serial numbers) to the same computer. 

You may find the serial number by:

```shell
lsusb -v > usb_devices.txt
```

Then look for `J-Link`.

For each dev-kit connected you will find something like:

```txt
Bus 003 Device 003: ID 1366:1051 SEGGER J-Link
Device Descriptor:
  bLength                18
  bDescriptorType         1
  bcdUSB               2.00
  bDeviceClass          239 Miscellaneous Device
  bDeviceSubClass         2 
  bDeviceProtocol         1 Interface Association
  bMaxPacketSize0        64
  idVendor           0x1366 SEGGER
  idProduct          0x1051 
  bcdDevice            1.00
  iManufacturer           1 SEGGER
  iProduct                2 J-Link
  iSerial                 3 001050230903
```

If using several probes connected to the same computer, edit each `Embed.toml` as follows:

- Uncomment `usb_vid`, `usb_pid`
- Uncomment `serial` and fill out the serial number as desired

---

## Setup power measurement

- Read the documentation for the PPK II.
  
- Preparing the DK:
  
  Cut the SB40 bridge (be careful not to break the surrounding electronics).

  | Board | Setting |
  | ----- | ------- |
  | Sw6   | DEFAULT |
  | Sw8   | On*     |
  | SW9   | VDD     | 

  Sw8 set to `On` when programming the device. Then turn `Off` and back `On` for measuring low power operation. 

- Connect the PKK II: 
  | PPK II | DK            |
  | ------ | ------------- |
  | GND    | P21 -         |
  | VOUT   | P22 VDD Upper |
  | VIN    | P22 VDD Lower |

  (Lower is the pin closer to the USB connector.)

- Launch the Power Profiler software.

  - Choose the PPK II Kit

  - Set it to `Source meter` and the output voltage to 3.3v.

  - Set it to `Ampere meter`, for doing the measurements. 

  - Enable power output `On` (button to the right)

  - Adjust sample rate and time depending on measurement scenario.

  You can use max sample rate to capture all peaks. It seems that you need to have the `Enable power output` to `On` even in `Ampere meter` mode, at least with the switch settings above. 

  Notice, you should have the J-Link USB connected at all times. The manual suggests that for re-programming you need to disconnect the PPK II from the DK, I found this NOT to be necessary as long as you stay in `Ampere meter` mode with the `Enable power output` set to `On`. This saved me a lot of time and effort and more importantly, less risk of connecting something wrong on re-compile #23.

---

## Examples

Before we go ahead to optimize the power consumption, let's first have a look at some examples. For more information see the [RTIC book](https://rtic.rs/1/book/en/).

Warmup:

- `examples/ex1`, Simple example to show the 1-1 relation between hardware tasks and interrupts handlers, and the prioritization done by the NVIC (Nested Vector Interrupt Controller).

- `examples/ex2`, This example shows how data can be shared between tasks in the RTIC system and how task-local data can be initialized and exclusively access by the corresponding task.

- `examples/ex3`, This example shows how software tasks can be defined and enqueued (spawned) for execution.

Now for some power measurements:

- `examples/ex4`, Low power, by `wfi` (wait for interrupt)

  Notice, to accurately measure power consumption you need to power cycle (use the power switch) the MCU to get it out from "debug mode".

  Make a measurement to confirm that you observe the expected behavior (about 4uA).

- `examples/ex5`, (Not so much) low power, as depending on the    core being clocked.

  TODO: Won't start after power on reset (likely assumes debugger).

  As the example does not work after power toggling, it is hard to see how low power consumption we might obtain while using SysTick.

  Let's try another approach:

- `examples/ex6`,  This example uses the nRF TIMER0 to implement the `Monotonic` trait.

  You should see a power consumption of some 1.5mA in idle as the deep sleep is not entered.

  After power cycling, the idle power should be reduced to some 400uA.

  Even further reductions might be possible by lowering the clock frequency and/or using the built in RTC timer. However, anything below 1mA is sufficient to showcase low power operation.
  
  Make a measurement to confirm that you observe the expected behavior, max current peaking below 10mA and idle power consumption at around 400uA. 

---

## Execution of the send/receive applications

To start the receiver:

```shell
cd nrf5x-prx
cargo embed --release
```

and to start the transmitter:

```shell
cd nrf5x-ptx
cargo embed --release
```

Running both applications on different dev-kits should allow you to see data being transmitted in both directions.

---

## Exercises:

---

## A) Verify that data is transmitted in both directions.
  
- A1) Do this exercise with a fellow student, one running the transmitter, one the receiver. If you choose to connect both dev-kits to the same computer, you need to setup the `Embed.toml` as described above in order to avoid conflicts when accessing the probes.

- A2) Add code to print the received payload on the receiver side.

  Verify that it works. Commit your changes and push the code.

- A3) Look at the transmission code. There you find two counters, `ct_tx`, `ct_rx`. Change the code so that the packet number `ct_tx` is transmitted with the payload. 

  Verify that it works (that the receiver prints the package number). Commit your changes and push your code.

  Hint: Use structured data, and the [ssmarshal](https://crates.io/crates/ssmarshal) crate.

  If you choose to use structured data, then you need to decode it on the receiver side as well using `ssmarshal`.

- A4) Now look again at the receiver. Figure out how to parse out the package number, and embed the received number as part of the response.

  Verify that 1) the number is parsed correctly, and that 2) the transmitter receives this number.

  Optional: Use structured data, and the [ssmarshal](https://crates.io/crates/ssmarshal) crate.

- A5) Look at the transmitter again. Figure out a way to decode the package number, and verify that the response had the correct package number. If already using `ssmarshal` this becomes trivial.

  Verify that it works, that you don't have any packet loss.

- A6) Optional: if package numbers mismatch (or an error occurs), implement a resend mechanism in the transmitter.

Commit and push all your changes.

---

## B) Power profiling.

In this part you will profile the power consumption both for the receiver and transmitter. Together with a fellow student carry out the exercise below (note, one student starts with B1 the other B2, then you switch roles).

First read the documentation for the Power Profiler Kit 2 (PPK2) and how to setup the power profiling for the nRF52840 DK.

- Install the Power Profiler app (see PPK 2 `Installing the Power Profiler app`).

- Prepare the nRF52840 DK. You need to cut SB40 (use a sharp tool and steady hand).

- Connect PPK2 and nRF528140 DK according to the PPK2 quick start guide. Make sure you have all wires correct else you might damage the equipment.

- B1) Start by profiling the transmitter. Make sure the application is running both transmitting and receiving data (for this both the transmitter and receiver must be up and running). Experiment wit different settings until you see a clear periodic pattern. Make a screenshot (named `b1_ptx.png`) and log (named `b1_ptx.log`) and store them in the `data` folder. Add these to your repo.

  What is the measured average power consumption.

  [Your answer here]

  What is the measured peak power consumption.

  [Your answer here]

  What is the interval between power peaks.

  [Your answer here]

- B2) Now repeat the procedure for the receiver. Name corresponding files `b2_prx.png` and `b2_prx.log`, place them in the `data` folder and add these to your repo.

  What is the measured average power consumption.

  [Your answer here]

  What is the measured peak power consumption (if any).

  [Your answer here]

  What is the interval between power peaks (if any).

  [Your answer here]

---

## C) Low power optimization.

In this part you will optimize the power consumption both for the receiver and transmitter. Like in the B part, together with a fellow student carry out the exercise below (note, one student starts with C1 the other with C2, then you will switch roles).

Both the transmitter and receiver are implemented using a traditional Arduino style busy loop. While this is straightforward and works for very simple applications, it has several drawbacks.

- It becomes cumbersome to serve several concurrent activities as the main loop needs to pool each activity frequently enough.

- It is hard to use power save features (like WFI) for more complex setups. 

- C1) We start by looking at the transmitter. You find `idle` that it waits for a `DELAY_FLAG` (set by the `TIMER1` interrupt). 

  RTIC provides timed messages with payload. Restructure the transmitter as a software task `transmit` being triggered either by the `radio` task (after processing), or by itself after a set delay (corresponding to the interval between peaks from B1). 
  
  - Hint1: You need to declare which interrupt RTIC should use to dispatch the software task (e.g. add dispatchers = [TIMER1] to the `app` attribute).

  - Hint2: Assign `transmit` a priority higher than 0 (`idle`) but lower than `radio/timer0` which are assigned priority 3, so 1 or 2 will both do.

  - Hint3: look at RTIC `Monotonic` timers (you can either use the SysTick Monotonic implementation, the Dwt Monotonic implementation, or a even native timer Monotonic implementation.

  - Hint4: Schedule the software task `transmit` once from the `init` in order to kick off the chain of transmissions.

  - Hint5: Since you have moved the transmission code from `idle` to the `transmit` task the loop will be just be an empty infinite loop.  

  Verify that your systems still works (that you send/receive data correctly).
  
  Now repeat the measurement from B1, name the files `c1_ptx.png`/`c1_ptx.log` respectively.

  You will likely find that was no significant difference in the power consumption. The reason is that in `idle` we are still "spinning" in an infinite loop. 

  Now in `idle`

  ```rust
  loop {
    rprintln!("goto sleep");
    asm::wfi; // go into sleep mode
    rprintln!("ehh still feeling sleepy...");
  }
  ```

  Now repeat the measurement from B1, name the files `c1_ptx_wfi.png`/`c1_ptx_wfi.log` respectively. Save all results in the `data` folder. 

  At this point your code should be free of pesky global variables, custom timer initialization code for timer1 etc. Make sure its nice, clean all the way.

  What is the measured average power consumption.

  [Your answer here]

  What is the measured peak power consumption (if any).

  [Your answer here]

  hat is the interval between power peaks (if any).

  [Your answer here]

  What power reduction (ratio, after/before (refer to B1)) did you obtain.

  [Your answer here]

  Commit your code changes and push everything to your git repo.

- C2) Now look at the receiver. This is bit simpler in design than the transceiver, but still there are things to be gained here. Follow the same scheme as in C1, break ut the package reception in `idle` into a `receive` software task, with dispatcher set to `TIMER1` and a priority larger than 0 and smaller than 3.

  Now repeat the measurement from B1, name the files `c1_prx_wfi.png`/`c1_prx_wfi.log` respectively. Save all results in the `data` folder. 

  At this point your code should be free of pesky global variables, custom timer initialization code for timer1 etc. Make sure its nice, clean all the way.

  What is the measured average power consumption.

  [Your answer here]

  What is the measured peak power consumption (if any).

  [Your answer here]

  hat is the interval between power peaks (if any).

  [Your answer here]

  What power reduction (ratio, after/before (refer to B2)) did you obtain.

  [Your answer here]

  Commit your code changes and push everything to your git repo.

---

## D) Further power savings (Optional)

Look into the nRF52840 documentation for additional power saving features. See if you can further reduce the power consumption.

- D1) Implement and document additional power save features.

  What power reduction (ratio, after/before did you obtain for the transmitter.

  [Your answer here]

  What power reduction (ratio, after/before did you obtain for the receiver.

  [Your answer here]

  Commit your code changes and push everything to your git repo.

---

## E) Learning outcomes

In this lab you have gained experience with: 

- power profiling of embedded applications

- the RTIC framework, Monotonic timers, message passing and software tasks
  
- power optimization leveraging the interrupt driven scheduling in RTIC together with WFI for entering sleep mode
