# Lab2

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

This allows you to connect several dev-kits (with different serial numbers to the same computer). 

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

If using several probes connected to the same computer:

- Uncomment `usb_vid`, `usb_pid`
- Uncomment `serial` and fill out the serial number as desired

## Execution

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

- A) Verify that data is transmitted in both directions.
  
  - A1) Do this exercise with a fellow student, one running the transmitter, one the receiver. If you choose to connect both dev-kits to the same computer, see above to avoid conflicts when accessing the probes.

  - A2) Add code to print the received payload on the receiver side.

    Verify that it works. Commit your changes and push the code.

  - A3) Look at the transmission code. There you find two counters, `ct_tx`, `ct_rx`. Change the code so that the packet number `ct_tx` is transmitted with the payload. 

    Verify that it works (that the receiver prints the package number). Commit your changes and push your code.

    Hint: Use structured data, and the [ssmarshal](https://crates.io/crates/ssmarshal) crate.

    If you choose to use structured data, then you need to decode it on the receiver side as well using `ssmarshal`.

  - A4) Now look again at the receiver. Figure out how to parse out the package number, and embed the received number as part of the response.

    Verify that 1) the number is parsed correctly, and that 2) the transmitter receives this number.

    Optional: Use structured data, and the [ssmarshal](https://crates.io/crates/ssmarshal) crate.

  - A5) Look at the transmitter again. Figure out a way to decode the package number, and verify that the response had the correct package number. If already using `ssmarchal` this becomes trivial.

    Verify that it works, that you don't have any packet loss.

    Optional: if package numbers mismatch (or an error occurs), implement a resend mechanism in the transmitter.




