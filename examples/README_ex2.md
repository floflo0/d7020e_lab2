# Ex2

Run the example, and paste a trace/output of execution:

```
init
18:51:21.686: t2, lock_free = 2
18:51:21.686: t2, state = 1337
18:51:21.686: t3, lock_free = 5
18:51:21.686: t3, state = 1338
18:51:21.686: t1, data  = 1
18:51:21.686: t2, t1_data = 42
18:51:21.686: idle, data = 1
18:51:21.686: t2, lock_free = 7
18:51:21.686: t2, state = 1339
```

Explain in your own words:

- What is the difference between shared, shared lock free resources and local resources?

Shared resources may be accessed by multiple tasks, so RTIC requires access
through a lock that prevents concurrent access. A shared resource marked
`#[lock_free]` is also shared, but RTIC grants each task exclusive access to
that resource based on its priority rules, so the task can use it directly
without a lock. A local resource belongs to one task.

- There are two ways to initialize local resources, explain the difference and purpose:

One way is to create a local resource in `init` and return it in the `Local`
struct, as with `t1_data = 41`. This is useful when its initial value depends on
startup setup or other initialized data. The other way is to declare it in the
task attribute, as with `state: u32 = 1335`. RTIC initializes that task-owned
resource from the declared value, and it persists between calls to that task.

- Why do we need to lock `shared`?

The `shared` value is non-atomic and can be accessed by both `idle` and `t1`. A
lock gives the caller exclusive mutable access while it updates or reads the
value, preventing a data race if an interrupt task preempts `idle`.

- What does the idle task do?

`idle` reads and prints `shared` under a lock, pends TIMER2, and then loops
forever. The loop is the background work when no interrupt task is ready.

- When is it run?

It starts after `init` has returned and all currently pending interrupt tasks
that can run have finished. It runs whenever no ready task can preempt it. An
interrupt can suspend it, after which it resumes when higher-priority work is
done.

- What other tasks are specified?

There are three other tasks: `t1`, `t2`, and `t3`.

- What interrupts are they bound to?

`t1` is bound to TIMER1, `t2` to TIMER2, and `t3` to TIMER3.

- When are they run?

They run when their corresponding interrupts are pending and enabled.
In `init`, TIMER1 is pended once, TIMER2 is pended twice, and TIMER3 once. NVIC
keeps one pending bit per interrupt, so the second TIMER2 pend does not queue
another invocation. `idle` later pends TIMER2 once more, causing the final `t2`
invocation.

- Now go back to the trace and explain step by step (for each line) what you see happening.

  Confirm with your answers to the above questions that you what you see is as expected.

```
init                               # The init task is ran.
18:51:21.686: t2, lock_free = 2    # The task 2 increment the shared lock_free by 2.
18:51:21.686: t2, state = 1337     # The task 2 increment its local state by 2.
18:51:21.686: t3, lock_free = 5    # The task 3 increment the shared lock_free by 3.
18:51:21.686: t3, state = 1338     # The task 3 increment its local state by 3.
18:51:21.686: t1, data  = 1        # The task 1 increment the shared lock by 1
18:51:21.686: t2, t1_data = 42     # The task 1 increment its local t1_data by 1
18:51:21.686: idle, data = 1       # The idle task starts.
18:51:21.686: t2, lock_free = 7    # The task 2 increment the shared lock_free by 2.
18:51:21.686: t2, state = 1339     # The task 2 increment its local state by 2.
```

- Lookup in the documentation the order of interrupts (TIMER2 vs TIMER3) what are their vector numbers?

`TIMER2` is number 10 and `TIMER3` is number 26.

- Explain how this affects scheduling.

When tasks have the same priority, the one with the smaller interrupt number
runs first. This is why task 2 runs before task 3.
