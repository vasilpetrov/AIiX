use spin::Mutex;
use crate::proc::{Process, ProcessState};

static SCHEDULER: Mutex<Scheduler> = Mutex::new(Scheduler::new());

struct Scheduler {
    ready_queue: [Option<u64>; 256],
    queue_head: usize,
    queue_tail: usize,
    current_pid: Option<u64>,
}

impl Scheduler {
    const fn new() -> Self {
        Self {
            ready_queue: [const { None }; 256],
            queue_head: 0,
            queue_tail: 0,
            current_pid: None,
        }
    }
    
    fn enqueue(&mut self, pid: u64) {
        if (self.queue_tail + 1) % 256 != self.queue_head {
            self.ready_queue[self.queue_tail] = Some(pid);
            self.queue_tail = (self.queue_tail + 1) % 256;
        }
    }
    
    fn dequeue(&mut self) -> Option<u64> {
        if self.queue_head != self.queue_tail {
            let pid = self.ready_queue[self.queue_head];
            self.ready_queue[self.queue_head] = None;
            self.queue_head = (self.queue_head + 1) % 256;
            pid
        } else {
            None
        }
    }
    
    fn schedule_next(&mut self) -> Option<u64> {
        if let Some(current) = self.current_pid {
            self.enqueue(current);
        }
        
        self.current_pid = self.dequeue();
        self.current_pid
    }
}

pub fn init() {
    info!("Scheduler initialized");
}

pub fn schedule() -> Option<u64> {
    SCHEDULER.lock().schedule_next()
}

pub fn add_to_schedule(pid: u64) {
    SCHEDULER.lock().enqueue(pid);
}

pub fn get_current_pid() -> Option<u64> {
    SCHEDULER.lock().current_pid
}