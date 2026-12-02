# Ex3

Run the example, and paste a trace/output of execution:

[Paste trace here]

```
init
14:05:09.417: t2, arg = 1
14:05:09.417: t2, data = 2
14:05:09.417: t2, state = 1336
14:05:09.417: t2, arg = 2
14:05:09.417: t2, data = 4
14:05:09.417: t2, state = 1337
14:05:09.417: t1, data  = 5
14:05:09.417: t2, t1_data = 42
14:05:09.417: idle, data = 5
14:05:09.417: t2, arg = 3
14:05:09.417: t2, data = 7
14:05:09.417: t2, state = 1338
```

Explain in your own words:

- What is the difference between software tasks and interrupt-bound tasks?

An interrupt-bound task runs when its hardware interrupt occurs. A software task
runs when the program requests it by spawning it.

- How are software tasks triggered for execution?

Software tasks are triggered by calling their `spawn` function, such as
`t2::spawn(1)`. This queues the task to run when the scheduler can execute it.

- What is the purpose of the `capacity` parameter?

[Your answer here]

The capacity is the number of times the task can be queued. By default, it is 1.

- What happens if you uncomment line `// t2::spawn(3).unwrap(); // Spawn #3`?

[Your answer here]

The `init` function runs and panics because the `t2` queue is full. There are
already two `t2` calls queued, and its capacity is 2, so the third `spawn` fails
and `unwrap()` panics.

- Fix the problem, and paste new trace of system:

[Paste output here]

Now task 2 runs three times before `idle`.

```
init
14:13:38.940: t2, arg = 1
14:13:38.940: t2, data = 2
14:13:38.940: t2, state = 1336
14:13:38.940: t2, arg = 2
14:13:38.940: t2, data = 4
14:13:38.940: t2, state = 1337
14:13:38.940: t2, arg = 3
14:13:38.940: t2, data = 6
14:13:38.940: t2, state = 1338
14:13:38.940: t1, data  = 7
14:13:38.940: t2, t1_data = 42
14:13:38.940: idle, data = 7
14:13:38.940: t2, arg = 3
14:13:38.940: t2, data = 9
14:13:38.940: t2, state = 1339
```
