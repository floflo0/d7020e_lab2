# Ex1

Run the example, and paste a trace/output of execution:

[Paste trace here]

```
init
11:48:53.589: t2
11:48:53.589: t1
11:48:53.589: idle
```

Explain in your own words:

- What does the init task do?

[Your answer here]

The init task sets two interrupts (`TIMER1` and `TIMER2`) to be triggred when it
finished.

- When is it run?

[Your answer here]

The init task is run at the startup of the program.

- What does the idle task do?

[Your answer here]

The idle task just print "idle" and loop forever.

- When is it run?

[Your answer here]

It's run when there no other task to run, so after the task 1 and 2.

- What other tasks are specified?

[Your answer here]

There two other task defined, the task 1 `t1` and the task 2 `t2`.

- What interrupts are they bound to?

[Your answer here]

The task 1 is bound to the `TIMER1` interrupt and the task 2 to the `TIMER2`
interrupt.

- When are they run?

[Your answer here]

They are run when the corresponding interrupt is fire by RTIC

- Explain the trace. Hint, what determines the order of execution.

[Your answer here]

The program first run the init task, then the task 2, then the task 1 and
finally the idle task.

It first run the task 2 because the `TIMER1` ad `TIMER2` are fired at the same
time but the task 2 as an higher priority.

Finally the idle task is run when there no other task to run so at the end.
