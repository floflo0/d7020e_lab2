# Ex4

In this example you will first verify that you have correctly setup your test-bed for doing power measurements. See [README.md](../README.md) for setup details.

## Ex4 A)

Once you have everything setup, run the code, you should see something like:

```shell
2023-11-29 12:11:01.415014844 +01:00:00 :init
```

Now press `START` in the `Power Profiler` app. You can stop measuring after a few seconds.

What is the displayed power consumption (expected is about 7-8mA)?

[Your answer here]

The displayed power consumption is 6.15 mA in average.

## Ex4 B)

Now uncomment the `asm::wfi` call (line 57) and re-run the experiment.

Now you should observe a lower power consumption (expected is about 1.5mA). If not, go back and check your setup.

[Your answer here]

The displayed power consumption is 2.32 mA in average.

## Ex4 C)

Finally, you should turn off power (SW8-Off), and turn it on again (SW8-On).

Now you should observer a significantly lower power consumption (about 3uA). If not, go back and check your setup.

[Your answer here]

It does nothing, the board don't even restart. The only way to restart it is to
switch the power output of the PKK off and on.
