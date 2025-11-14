# Lab2

In this lab you will learn how RTIC application are structured. As an example we will cover wireless communication, power profiling and low-power optimization.

---

## Learning objectives

In this lab you become familiar and comfortable with RTIC:

- Tasks, init, idle, software tasks and interrupt triggered (hardware) tasks.

- Resources

  - Shared, and shared lock free,

  - Local resources, initiated either by idle or locally,

  - pending of interrupt triggered tasks

- Scheduling

  - spawning of software tasks

  - capacity of message queues

- Timing

  - the use of Monotonic timers in RTIC

Later we will look at the formal model behind RTIC and you will learn how RTIC applications can be analyzed (actually you will implement your own analysis tool).

Power characterization and optimization comprises a huge variety of (more or less) dirty `life hacks`. In this course, you get familiar with common techniques required:

- Accurate measurements for both power and execution time profiling/estimation.

- Optimizations for reducing active time power consumption (minimizing clock cycles required by caching, run from ram etc.)

- Optimization for reducing sleep time power consumption (optimizing timer performance of high precision timer(s), and/or the adoption of low power/precision RTC)
- System level optimizations by smart/adaptive scheduling.

Rust RTIC provides an excellent outset for implementing robust and power efficient applications.

- CPU and memory efficient binaries

- Zero-cost resource handling with guarantees to race- and deadlock free execution

- Predictable scheduling (later we look into schedulability analysis in more detail)

---

## Resources

- [nRF52840 DK](https://www.nordicsemi.com/Products/Development-hardware/nrf52840-dk), dev-kit documentation.

- [Power-Profiler-Kit-2](https://www.nordicsemi.com/Products/Development-hardware/Power-Profiler-Kit-2), power profiler documentation.

- [nRF Connect for Desktop](https://www.nordicsemi.com/Products/Development-tools/nRF-Connect-for-desktop/Download#infotabs), install the "installer" and from there.

---

## Setup multiple probes

First check that you have the `lsusb` tool installed. If not you can install it under arch by:

```shell
yay usbutils
```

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

Install the `nrfconnect` application, and under linux setup the `nrf-udev` rules (to grant access to the PPK II from user space). Under arch linux run:

```shell
yay -S nrfconnect-appimage
yay -S nrf-udev
```

You likely need to log-out/login (or reboot) to make sure the `udev` rules have taken effect.

### Note for Mac/other distro users

You can also source nRF Connect from the official [Nordic Semi website](https://www.nordicsemi.com/Products/Development-tools/nRF-Connect-for-Desktop/Download#infotabs)

You might be prompted by the application to install a newer version of SEGGER J-Link (V.8.18). This is the pragmatic approach, you may follow the link in the warning message ( https://www.segger.com/downloads/jlink/ ), and install J-Link 8.18 (this is what i had to do on my MacOS setup). I expect skipping this update should also mostly work, but there is no reason to believe updating is somehow detrimental.

From here, on MacOS, the tool should just work, on Linux distros, you might also need to set up e.g. udev rules (this is done automatically by the Arch `nrf-udev` package, one might also exist for your distro, otherwise, [here](https://github.com/NordicSemiconductor/nrf-udev) is a good place to start looking).

Now connect a micro-USB cable between the PPK II (Data Port) and your host. Start the `nrfconnect` application and choose the `Power Profiler`. You should now be able to select the device on the left panel. If you don't see the device, check the error log. Possible errors include:

- your `udev` rules are not correctly setup
- your USB cable is broken (or charging only), or
- you have not connected it to the right USB port of the PPK II.

### Board setup

- Read the documentation for the PPK II.
- Preparing the DK:

  Cut the SB40 bridge (be careful not to break the surrounding electronics).

  | Board | Setting |
  | ----- | ------- |
  | Sw6   | DEFAULT |
  | Sw8   | On\*    |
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
