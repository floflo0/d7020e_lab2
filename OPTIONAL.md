# Optional assignments for higher grades

## D) Further power savings (Optional)

In the `README.md` assignment D gives the opportunities for you to explore further power savings towards higher grades. 

Here you find some specifics that might be helpful towards this end:

- In general it is favorable to finish code execution as fast as possible to get back to sleep mode. In `d7020e_lab1` we looked into code execution time, in particular you investigated the effect of instruction caching (for flash memory access) as well as (optionally) running code from RAM. 
  
  In this lab, the `nrf5x-ptx` and `nrf5x-prx` examples uses the radio, which likely dominates the power consumption when the MCU is active (not sleeping). This may make it hard to observe the effects to power consumption for the code execution per-se. Instead you may take the outset from `ex6`, and take the `timed_loop` from `d7020e_lab1` as a fictive "work load", executed in the `blink` task.

  When measuring, as usual use the "Ampere meter" mode, measure over N periods (larger N improves the accuracy as intermittent noise is averaged out). It is important that your selected window covers N periods exactly (or as close as possible) as the difference is huge between power active and sleep.

  Some possible characterizations (max, min, average over N periods):

  Hint: make individual files in the `examples` folder for each test, that way you can easy go back an re-run the test without altering any code.

  - Baseline: Code from flash, no cache, debug build, no asm:wfi (comment out `wfi` in `idle`). This should give you the worst case power consumption.

  - Code from flash, no cache, debug build, with `wfi`.

  - Code from flash, no cache, release build, with and without `wfi`.

  In the following use the `wfi` (as it does not make any sense not to).

  - Code from flash, with cache (try to find best alignment).

  - Code from RAM (accessed over D-bus, see `d7020e_lab1`). Make sure you don't activate the cache as it adds to the power draw.

  - Code from RAM (accessed over I-bus).

  Other things that you might look into is the `SYSTEM_OFF` mode (forcing a reset on wake), and the RAM retention options. Notice, even in `SYSTEM_ON` mode retention can be controlled for sleep (`wfi`/`wfe`), see section 5.3.5. 
  
  You may want to change the memory layout (`memory.x`, see `d7050e_lab1`) to reduce memory size to one bank (forcing both stack and heap to the same bank if running from RAM). 

- Monotonic: The `ex6` example uses the `Monotonic` timer implementation given in the `lib` using the high precision timer(s). 
  
  - You can experiment with the timer resolution (clock source and prescaler) to further reduce the (dynamic) power consumption of the timer.

  - Instead of the high precision timer you can use the built in RTC (low precision, low precision timer). You may use this implementation as an outset: [RTC Monotonic](https://gist.github.com/korken89/fe94a475726414dd1bce031c76adc3dd). Notice, you may need to setup the 32kHz external oscillator separately.

  You can experiment with the timer based on the `ex6`, once you got it working as intended you may adopt the improved timer to the `nrf5x-ptx` application.

- Radio characterization and optimization. Investigate how you can make efficient use of the `TXPOWER` (gain in db), and the `POWER` (on/off) for the radio device. You may choose to focus on either the `nrf5x-ptx`, the `nrf5x-prx` or both.

  AFAIK, the radio will be automatically disabled when put in sleep mode so the `POWER` setting might not be applicable in the simple scenario where we do no work besides transmitting radio, but you can a fictive workload (e.g., `timed_loop`, and characterize power save by turning the `POWER` off).

  On the `prx` side the given implementation busy waits for incoming data. You can use a monotonic timer to schedule a listening window. For this to be robust you must for first transmission busy wait to synchronize the schedule. Implement a simple regulator that adjusts the schedule towards a target pre-listening window (e.g., 100ms). By shrinking the pre-listening window to 10ms, 1ms, 0.1ms etc. further power savings should be possible. (We need the regulator to compensate for clock drift in between systems, the size of the window is determined from the jitter in the schedule and the setup time for the radio.)

  As mentioned above, you can use the RTC timer for power efficient scheduling. However, precision will likely be too poor for the receiver, since we want a tight/small window. For the sender however, we can use a low precision timer as long as:

  - the jitter is small/bounded (which should be a key property of any RTC), and
  
  - a regulator on the receiver side tracking the sender period.

## D2) Further characterizations or RTIC

  The examples `ex2` and `ex3` demonstrates resource sharing for hardware and software tasks respectively. In `d7020e_lab` you examined the generated assembly to find the correspondence between the source code and the binary. As an optional assignment, analyze the generated code for `idle` and `tasks` for the examples `ex2` and `ex3`. 
  
  Hint: To reduce noise, copy the `ex2/ex3` files and remove (or comment out) all tracing code (`rprintln`), we are merely interested to confirm the Zero-cost property of RTIC regarding resource handling.

  For each task, identify the assembly code for:
  
  - setting up the resource address(es)
  
  - accessing/mutating the resource(s)

  - establishing critical section(s) using the BASEPRI register


## Learning outcomes

Power characterization and optimization comprises a huge variety of (more or less) dirty `life hacks`. In this course, you get familiar with common techniques required:

- Accurate measurements for both power and execution time profiling/estimation.

- Optimizations for reducing active time power consumption (minimizing clock cycles required by caching, run from ram etc.)

- Optimization for reducing sleep time power consumption (optimizing timer performance of high precision timer(s), and/or the adoption of low power/precision RTC)
  
- System level optimizations by smart/adaptive scheduling.

Rust RTIC provides an excellent outset for implementing robust and power efficient applications.

- CPU and memory efficient binaries

- Zero-cost resource handling with guarantees to race- and deadlock free execution

- Predictable scheduling (later we look into schedulability analysis in more detail)


  