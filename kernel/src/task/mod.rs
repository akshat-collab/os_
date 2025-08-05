//! Advanced Task Management and Process Scheduling System
//! Provides cooperative multitasking, process isolation, and advanced scheduling algorithms

pub mod executor;
pub mod keyboard;
pub mod simple_executor;
pub mod scheduler;

use alloc::{
    collections::{BTreeMap, VecDeque},
    sync::Arc,
    task::Wake,
    vec::Vec,
};
use core::{
    future::Future,
    pin::Pin,
    sync::atomic::{AtomicU64, Ordering},
    task::{Context, Poll, Waker},
};
use crossbeam_queue::ArrayQueue;
use spin::{Mutex, RwLock};

/// Unique task identifier
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct TaskId(u64);

impl TaskId {
    fn new() -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(0);
        TaskId(NEXT_ID.fetch_add(1, Ordering::Relaxed))
    }
}

/// Task priority levels
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Priority {
    Idle = 0,
    Low = 1,
    Normal = 2,
    High = 3,
    RealTime = 4,
}

/// Task states
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Ready,
    Running,
    Blocked,
    Terminated,
    Zombie,
}

/// Process Control Block (PCB)
#[derive(Debug)]
pub struct ProcessControlBlock {
    pub id: TaskId,
    pub parent_id: Option<TaskId>,
    pub priority: Priority,
    pub state: TaskState,
    pub cpu_time: u64,
    pub memory_usage: usize,
    pub start_time: u64,
    pub name: &'static str,
    pub exit_code: Option<i32>,
}

impl ProcessControlBlock {
    pub fn new(id: TaskId, name: &'static str, priority: Priority) -> Self {
        Self {
            id,
            parent_id: None,
            priority,
            state: TaskState::Ready,
            cpu_time: 0,
            memory_usage: 0,
            start_time: crate::time::get_current_time(),
            name,
            exit_code: None,
        }
    }
}

/// Task structure
pub struct Task {
    id: TaskId,
    future: Pin<Box<dyn Future<Output = ()>>>,
    pcb: ProcessControlBlock,
}

impl Task {
    pub fn new(future: impl Future<Output = ()> + 'static, name: &'static str) -> Task {
        let id = TaskId::new();
        Task {
            id,
            future: Box::pin(future),
            pcb: ProcessControlBlock::new(id, name, Priority::Normal),
        }
    }

    pub fn with_priority(
        future: impl Future<Output = ()> + 'static,
        name: &'static str,
        priority: Priority,
    ) -> Task {
        let id = TaskId::new();
        let mut pcb = ProcessControlBlock::new(id, name, priority);
        pcb.priority = priority;
        Task {
            id,
            future: Box::pin(future),
            pcb,
        }
    }

    fn poll(&mut self, context: &mut Context) -> Poll<()> {
        self.pcb.state = TaskState::Running;
        let result = self.future.as_mut().poll(context);
        if result.is_ready() {
            self.pcb.state = TaskState::Terminated;
        } else {
            self.pcb.state = TaskState::Ready;
        }
        result
    }
}

/// Task waker implementation
struct TaskWaker {
    task_id: TaskId,
    task_queue: Arc<ArrayQueue<TaskId>>,
}

impl TaskWaker {
    fn new(task_id: TaskId, task_queue: Arc<ArrayQueue<TaskId>>) -> Waker {
        Waker::from(Arc::new(TaskWaker {
            task_id,
            task_queue,
        }))
    }

    fn wake_task(&self) {
        self.task_queue.push(self.task_id).expect("task_queue full");
    }
}

impl Wake for TaskWaker {
    fn wake(self: Arc<Self>) {
        self.wake_task();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.wake_task();
    }
}

/// Multi-level feedback queue scheduler
pub struct MultiLevelFeedbackQueue {
    queues: [VecDeque<TaskId>; 5], // One queue per priority level
    time_slices: [u64; 5],         // Time slice for each priority level
    current_time_slice: u64,
    current_priority: Priority,
}

impl MultiLevelFeedbackQueue {
    pub fn new() -> Self {
        Self {
            queues: [
                VecDeque::new(), // Idle
                VecDeque::new(), // Low
                VecDeque::new(), // Normal
                VecDeque::new(), // High
                VecDeque::new(), // RealTime
            ],
            time_slices: [100, 75, 50, 25, 10], // ms
            current_time_slice: 0,
            current_priority: Priority::RealTime,
        }
    }

    pub fn add_task(&mut self, task_id: TaskId, priority: Priority) {
        self.queues[priority as usize].push_back(task_id);
    }

    pub fn get_next_task(&mut self) -> Option<(TaskId, Priority)> {
        // Check real-time tasks first
        for priority_level in (0..5).rev() {
            if let Some(task_id) = self.queues[priority_level].pop_front() {
                let priority = match priority_level {
                    0 => Priority::Idle,
                    1 => Priority::Low,
                    2 => Priority::Normal,
                    3 => Priority::High,
                    4 => Priority::RealTime,
                    _ => Priority::Normal,
                };
                self.current_priority = priority;
                self.current_time_slice = self.time_slices[priority_level];
                return Some((task_id, priority));
            }
        }
        None
    }

    pub fn demote_task(&mut self, task_id: TaskId, current_priority: Priority) {
        let new_priority = match current_priority {
            Priority::RealTime => Priority::High,
            Priority::High => Priority::Normal,
            Priority::Normal => Priority::Low,
            Priority::Low => Priority::Idle,
            Priority::Idle => Priority::Idle,
        };
        self.add_task(task_id, new_priority);
    }

    pub fn promote_task(&mut self, task_id: TaskId, current_priority: Priority) {
        let new_priority = match current_priority {
            Priority::Idle => Priority::Low,
            Priority::Low => Priority::Normal,
            Priority::Normal => Priority::High,
            Priority::High => Priority::RealTime,
            Priority::RealTime => Priority::RealTime,
        };
        self.add_task(task_id, new_priority);
    }
}

/// Process statistics
#[derive(Debug, Default)]
pub struct ProcessStats {
    pub total_processes: u64,
    pub running_processes: u64,
    pub blocked_processes: u64,
    pub context_switches: u64,
    pub cpu_utilization: f32,
}

/// Global process manager
pub struct ProcessManager {
    tasks: BTreeMap<TaskId, Task>,
    scheduler: MultiLevelFeedbackQueue,
    process_stats: ProcessStats,
    task_queue: Arc<ArrayQueue<TaskId>>,
    waker_cache: BTreeMap<TaskId, Waker>,
}

impl ProcessManager {
    pub fn new() -> Self {
        Self {
            tasks: BTreeMap::new(),
            scheduler: MultiLevelFeedbackQueue::new(),
            process_stats: ProcessStats::default(),
            task_queue: Arc::new(ArrayQueue::new(100)),
            waker_cache: BTreeMap::new(),
        }
    }

    pub fn spawn(&mut self, task: Task) {
        let task_id = task.id;
        let priority = task.pcb.priority;
        
        if self.waker_cache.get(&task_id).is_none() {
            let waker = TaskWaker::new(task_id, Arc::clone(&self.task_queue));
            self.waker_cache.insert(task_id, waker);
        }

        self.scheduler.add_task(task_id, priority);
        self.tasks.insert(task_id, task);
        self.process_stats.total_processes += 1;
    }

    pub fn run_ready_tasks(&mut self) {
        while let Some((task_id, _priority)) = self.scheduler.get_next_task() {
            if let Some(task) = self.tasks.get_mut(&task_id) {
                let waker = self.waker_cache
                    .get(&task_id)
                    .expect("missing waker for task")
                    .clone();
                let mut context = Context::from_waker(&waker);
                
                match task.poll(&mut context) {
                    Poll::Ready(()) => {
                        self.tasks.remove(&task_id);
                        self.waker_cache.remove(&task_id);
                        self.process_stats.total_processes -= 1;
                    }
                    Poll::Pending => {
                        // Task will be woken up later
                    }
                }
                
                self.process_stats.context_switches += 1;
            }
        }

        // Handle woken tasks
        while let Some(task_id) = self.task_queue.pop() {
            if let Some(task) = self.tasks.get(&task_id) {
                self.scheduler.add_task(task_id, task.pcb.priority);
            }
        }
    }

    pub fn get_process_stats(&self) -> &ProcessStats {
        &self.process_stats
    }

    pub fn kill_task(&mut self, task_id: TaskId) -> bool {
        if let Some(mut task) = self.tasks.remove(&task_id) {
            task.pcb.state = TaskState::Terminated;
            task.pcb.exit_code = Some(-1); // Killed
            self.waker_cache.remove(&task_id);
            self.process_stats.total_processes -= 1;
            true
        } else {
            false
        }
    }

    pub fn list_processes(&self) -> Vec<&ProcessControlBlock> {
        self.tasks.values().map(|task| &task.pcb).collect()
    }
}

/// Global process manager instance
pub static PROCESS_MANAGER: Mutex<ProcessManager> = Mutex::new(ProcessManager::new());

/// Initialize process management
pub fn init_process_management() {
    log::info!("Process management system initialized");
}

/// Spawn a new task
pub fn spawn_task(task: Task) {
    PROCESS_MANAGER.lock().spawn(task);
}

/// Run ready tasks
pub fn run_scheduler() {
    PROCESS_MANAGER.lock().run_ready_tasks();
}

/// Get process statistics
pub fn get_process_statistics() -> ProcessStats {
    *PROCESS_MANAGER.lock().get_process_stats()
}

/// Kill a process
pub fn kill_process(task_id: TaskId) -> bool {
    PROCESS_MANAGER.lock().kill_task(task_id)
}

/// List all processes
pub fn list_all_processes() -> Vec<ProcessControlBlock> {
    PROCESS_MANAGER.lock()
        .list_processes()
        .into_iter()
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::boxed::Box;

    #[test]
    fn test_task_creation() {
        let task = Task::new(async {}, "test_task");
        assert_eq!(task.pcb.name, "test_task");
        assert_eq!(task.pcb.state, TaskState::Ready);
    }

    #[test]
    fn test_scheduler() {
        let mut scheduler = MultiLevelFeedbackQueue::new();
        let task_id = TaskId::new();
        
        scheduler.add_task(task_id, Priority::High);
        let next = scheduler.get_next_task();
        
        assert!(next.is_some());
        assert_eq!(next.unwrap().0, task_id);
    }
}
