# LunarOS Scheduler

## Overview

The scheduler implements preemptive priority-based multitasking with support for SMP (symmetric multiprocessing) and real-time scheduling policies.

## Scheduling Policies

### FIFO (First-In, First-Out)

- Used for real-time tasks
- Tasks run until they yield or are preempted by a higher-priority task
- No time slicing

### Round-Robin

- Used for normal-priority tasks
- Each task gets a fixed time slice (quantum)
- Tasks are cycled through in order

### Deadline

- Used for latency-sensitive tasks
- Earliest deadline first scheduling
- Guarantees deadline compliance when possible

## Priority Levels

- **0-63**: Real-time priorities (highest)
- **64-127**: High priorities
- **128-191**: Normal priorities (default)
- **192-255**: Idle priorities (lowest)

## SMP Support

Each CPU core maintains its own runqueue for lockless scheduling. Load balancing is performed periodically to distribute tasks evenly across cores.

### Runqueue Structure

- Per-CPU runqueue with priority-ordered task lists
- Lock-free operations using atomic primitives
- Load balancing daemon runs on each core

### Context Switching

Context switches are handled by the architecture-specific code:
1. Save current task state (registers, FPU, etc.)
2. Update task state to Runnable
3. Select next task from runqueue
4. Restore next task state
5. Switch address space if needed

## Task States

| State | Description |
|-------|-------------|
| New | Task is being created |
| Runnable | Task is ready to run |
| Running | Task is currently executing |
| Waiting | Task is waiting for an event |
| Blocked | Task is blocked on a resource |
| Dead | Task has exited |

## Scheduling Algorithm

The scheduler uses a priority queue with O(log n) insertion and O(1) extraction of the highest-priority task. The algorithm is designed to be deterministic and predictable, with minimal overhead.

### Preemption

Preemption occurs when:
1. A higher-priority task becomes runnable
2. The current task's time slice expires
3. The current task yields the CPU
4. An interrupt handler requests rescheduling

### Load Balancing

Load balancing is performed when:
1. A CPU core's runqueue is empty
2. A task's priority changes significantly
3. Periodic load balance timer fires

The load balancer migrates tasks from overloaded cores to underloaded cores to ensure even distribution.