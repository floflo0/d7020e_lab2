# Ex5

In this example you see how we can interface a LED (using the `nrf52840_hal` implementing the `embedded_hal::digital::v2::OutputPin`) trait.

The example also showcase the use of the ARM defined `SysTick` timer to implement an RTIC monotonic (steadily increasing) timer. This timer can then be used to define the temporal behavior of your application. In this case a periodic behavior free of accumulated drift.

## Ex5 A)

Run the application an measure the power.

What is the measured peak power consumption?

[Your answer here]

The measured peak consumption is 3.53 mA.

What is the power consumption in sleep (WFI)?

[Your answer here]

The measured consumption in sleep is 1.47 mA.

## Ex5 B)

Now repeat the experiment after power cycling (SW8-Off and then SW8-On again).

What is the measured peak power consumption?

[Your answer here]

The measured peak consumption is 12.80 uA.

What is the power consumption in sleep (WFI)?

[Your answer here]

The measured consumption in sleep is 2.41 uA.

Notice, at this point the application is no longer working, as the `Core` clock is stopped we don't get any `SysTick` interrupts, and thus the LED will not blink.
