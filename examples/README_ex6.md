# Ex6

In Ex5 the use of `SysTick` prevented the MCU core from going into sleep (as `SysTick` is implemented as part of the ARM provided core). I

Here we instead we use the `nrf52840` `TIMER0` peripheral to implement an RTIC `Monotonic` (steadily increasing) timer.

## Ex6 A)

Run the application an measure the power.

What is the measured peak power consumption?

[Your answer here]

The measured peak power consumption is 2.35 mA.

What is the power consumption in sleep (WFI)?

[Your answer here]

The measured power consumption in sleep is 1.47 mA.

What is the power consumption in sleep (WFI) after power cycling?

[Your answer here]

After power cycling, the power consumption in sleep is 442 uA.

## Ex6 B)

Now check the [nrF52840](https://docs-be.nordicsemi.com/bundle/ps_nrf52840/attach/nRF52840_PS_v1.11.pdf?_LANG=enus) product specification, Section 5.2 Current consumption.

Relate in your own words the results from Ex4, Ex5 and Ex6 to the information given in the product specification:

- `5.2.1.1 Sleep - System ON, full 256 kB RAM retention, wake on any event` (the complete system in sleep without any peripherals active)
- `5.2.1.3 CPU running` (the contribution from by the core itself for just running),
- `5.2.1.9 TIMER running` (the contribution from a peripheral timer), etc.

[Your findings here]

When the system is ON, with full 256 kB RAM retention, and it wake on any event
it consume 2.35 uA which is the expected value in the exercice 4.

When the CPU in running, it consume between 2.8 mA and 6.3 mA which and the
value of exercice 5 are in that range.

When the timer is running, it consume between 418 uA and 823 uA.
