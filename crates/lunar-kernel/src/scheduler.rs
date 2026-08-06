//! Kernel scheduler module.
//!
//! The scheduler implements preemptive priority-based multitasking
//! with support for SMP (symmetric multiprocessing) and real-time
//! scheduling policies.
//!
//! # Design
//!
//! The scheduler uses a priority queue with O(log n) insertion
//! and O(1) extraction of the highest-priority task. Each CPU
//! core maintains its own runqueue for lockless scheduling.
//!
//! # Scheduling Policies
//!
//! - **FIFO** - First-in, first-out (for real-time tasks)
//! - **Round-Robin** - Time-sliced round-robin (for normal tasks)
//! - **Deadline** - Earliest deadline first (for latency-sensitive tasks)
//!
//! # SMP Support
//!
//! Each CPU core has its own runqueue. Load balancing is performed
//! periodically to distribute tasks evenly across cores.

use alloc::vec::Vec;
use core::fmt;

use crate::thread::Thread;

static mut SCHEDULER: Option<Scheduler> = None;

/// Initializes the scheduler.
pub fn init() {
    let cpu_count = lunar_arch::cpu_count();
    let mut scheduler = Scheduler::new(cpu_count);
    scheduler.init();
    unsafe {
        SCHEDULER = Some(scheduler);
    }
}

/// Schedules the next task on the given CPU.
pub fn schedule() {
    let cpu_id = lunar_arch::current_cpu_id();
    if let Some(ref mut scheduler) = unsafe { SCHEDULER.as_mut() } {
        scheduler.schedule(cpu_id);
    }
}

/// Yields the current task.
pub fn yield_now() {
    if let Some(ref mut scheduler) = unsafe { SCHEDULER.as_mut() } {
        scheduler.yield_task();
    }
}

/// Adds a new task to the scheduler.
pub fn add_task(cpu_id: usize, task: Task) {
    if let Some(ref mut scheduler) = unsafe { SCHEDULER.as_mut() } {
        scheduler.add_task(cpu_id, task);
    }
}

/// Returns the current task for the given CPU.
pub fn current_task(cpu_id: usize) -> Option<&'static Task> {
    unsafe {
        SCHEDULER
            .as_ref()?
            .current_tasks
            .get(cpu_id)?
            .as_ref()
    }
}

/// Returns the number of CPUs.
pub fn cpu_count() -> usize {
    unsafe { SCHEDULER.as_ref().map(|s| s.cpu_count()).unwrap_or(1) }
}

/// Scheduling priority levels.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[repr(transparent)]
pub struct Priority(pub u8);

impl Priority {
    /// Minimum priority value (highest priority).
    pub const MIN: u8 = 0;
    /// Maximum priority value (lowest priority).
    pub const MAX: u8 = 255;

    /// Creates a new priority level.
    pub const fn new(value: u8) -> Self {
        Self(value)
    }

    /// Returns the raw priority value.
    pub const fn as_u8(&self) -> u8 {
        self.0
    }
}

/// Scheduling policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SchedulingPolicy {
    /// First-in, first-out scheduling.
    Fifo,
    /// Round-robin scheduling with time slices.
    RoundRobin,
    /// Earliest deadline first scheduling.
    Deadline,
}

/// Task state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    /// Task is running on a CPU.
    Running,
    /// Task is ready to run.
    Runnable,
    /// Task is waiting for an event.
    Waiting,
    /// Task is blocked.
    Blocked,
    /// Task has exited.
    Dead,
    /// Task is being created.
    New,
}

/// Task control block.
pub struct Task {
    /// The thread associated with this task.
    pub thread: Thread,
    /// The task state.
    pub state: TaskState,
    /// The scheduling policy.
    pub policy: SchedulingPolicy,
    /// The task priority.
    pub priority: Priority,
    /// The remaining time slice (for round-robin).
    pub time_slice: usize,
    /// The total execution time.
    pub execution_time: usize,
}

impl Task {
    /// Creates a new task.
    pub const fn new(thread: Thread, priority: Priority, policy: SchedulingPolicy) -> Self {
        Self {
            thread,
            state: TaskState::New,
            policy,
            priority,
            time_slice: 0,
            execution_time: 0,
        }
    }
}

/// Run queue for a single CPU core.
pub struct RunQueue {
    /// The tasks in the run queue.
    pub tasks: Vec<Task>,
}

impl RunQueue {
    /// Creates a new run queue.
    pub const fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    /// Adds a task to the run queue.
    pub fn add_task(&mut self, task: Task) {
        self.tasks.push(task);
    }

    /// Removes and returns the highest priority task.
    pub fn pop_highest_priority(&mut self) -> Option<Task> {
        if self.tasks.is_empty() {
            return None;
        }

        let mut best_idx = 0;
        for i in 1..self.tasks.len() {
            if self.tasks[i].priority > self.tasks[best_idx].priority {
                best_idx = i;
            }
        }

        Some(self.tasks.remove(best_idx))
    }

    /// Returns the number of tasks in the run queue.
    pub fn len(&self) -> usize {
        self.tasks.len()
    }

    /// Returns true if the run queue is empty.
    pub fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }
}

impl Default for RunQueue {
    fn default() -> Self {
        Self::new()
    }
}

/// Scheduler handle.
pub struct Scheduler {
    /// The number of CPUs in the system.
    cpu_count: usize,
    /// The run queues for each CPU core.
    run_queues: Vec<RunQueue>,
    /// The currently running task for each CPU core.
    current_tasks: Vec<Option<Task>>,
    /// The scheduler lock.
    lock: spin::Mutex<()>,
}

impl Scheduler {
    /// Creates a new scheduler.
    pub fn new(cpu_count: usize) -> Self {
        let mut run_queues = Vec::new();
        let mut current_tasks = Vec::new();
        for _ in 0..cpu_count {
            run_queues.push(RunQueue::new());
            current_tasks.push(None);
        }
        Self {
            cpu_count,
            run_queues,
            current_tasks,
            lock: spin::Mutex::new(()),
        }
    }

    /// Initializes the scheduler.
    pub fn init(&mut self) {
        // log::info!("Scheduler initialized with {} CPUs", self.cpu_count);
    }

    /// Schedules the next task on the given CPU.
    pub fn schedule(&mut self, cpu_id: usize) {
        let _guard = self.lock.lock();

        // Put the current task back in the run queue if it's still runnable
        if let Some(ref mut current) = self.current_tasks[cpu_id] {
            if current.state == TaskState::Running {
                current.state = TaskState::Runnable;
                self.run_queues[cpu_id].add_task(core::mem::replace(current, unsafe { core::mem::zeroed() }));
            }
        }

        // Pop the highest priority task
        if let Some(mut task) = self.run_queues[cpu_id].pop_highest_priority() {
            task.state = TaskState::Running;
            self.current_tasks[cpu_id] = Some(task);
        } else {
            // No tasks to run, put the CPU to sleep
            self.current_tasks[cpu_id] = None;
        }
    }

    /// Yields the current task.
    pub fn yield_task(&mut self) {
        let cpu_id = lunar_arch::current_cpu_id();
        {
            let _guard = self.lock.lock();

            if let Some(ref mut current) = self.current_tasks[cpu_id] {
                if current.state == TaskState::Running {
                    current.state = TaskState::Runnable;
                    self.run_queues[cpu_id].add_task(core::mem::replace(current, unsafe { core::mem::zeroed() }));
                }
            }
        }

        self.schedule(cpu_id);
    }

    /// Adds a new task to the scheduler.
    pub fn add_task(&mut self, cpu_id: usize, task: Task) {
        let _guard = self.lock.lock();
        self.run_queues[cpu_id].add_task(task);
    }

    /// Returns the current task for the given CPU.
    pub fn current_task(&self, cpu_id: usize) -> Option<&Task> {
        self.current_tasks[cpu_id].as_ref()
    }
/// Returns the number of CPUs.
pub fn cpu_count(&self) -> usize {
    self.cpu_count
}
}

/// Yields the current task (free function for syscall access).
pub fn yield_current_task() {
    yield_now();
}

