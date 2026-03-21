use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::cell::UnsafeCell;

pub const MAX_MESSAGE_SIZE: usize = 256;
pub const MAX_QUEUE_LENGTH: usize = 10;

#[derive(Debug, Clone)]
pub struct Message {
    pub sender: u64,   // PID of sender
    pub receiver: u64, // PID of receiver
    pub data: Vec<u8>, // Message data
    pub msg_type: u32, // Message type (user-defined)
}

impl Message {
    pub fn new(sender: u64, receiver: u64, data: &[u8], msg_type: u32) -> Self {
        Message {
            sender,
            receiver,
            data: data.to_vec(),
            msg_type,
        }
    }

    pub fn size(&self) -> usize {
        self.data.len()
    }
}

pub struct MessageQueue {
    queue: UnsafeCell<VecDeque<Message>>,
    max_length: usize,
}

unsafe impl Sync for MessageQueue {}

impl MessageQueue {
    pub const fn new(max_length: usize) -> Self {
        MessageQueue {
            queue: UnsafeCell::new(VecDeque::new()),
            max_length,
        }
    }

    pub fn send(&self, message: Message) -> Result<(), &'static str> {
        unsafe {
            let queue = &mut *self.queue.get();

            if queue.len() >= self.max_length {
                return Err("Message queue is full");
            }

            if message.size() > MAX_MESSAGE_SIZE {
                return Err("Message too large");
            }

            queue.push_back(message);
            Ok(())
        }
    }

    pub fn receive(&self) -> Option<Message> {
        unsafe {
            let queue = &mut *self.queue.get();
            queue.pop_front()
        }
    }

    pub fn peek(&self) -> Option<&'static Message> {
        unsafe {
            let queue = &*self.queue.get();
            queue.front()
        }
    }

    pub fn is_empty(&self) -> bool {
        unsafe {
            let queue = &*self.queue.get();
            queue.is_empty()
        }
    }

    pub fn len(&self) -> usize {
        unsafe {
            let queue = &*self.queue.get();
            queue.len()
        }
    }

    pub fn clear(&self) {
        unsafe {
            let queue = &mut *self.queue.get();
            queue.clear();
        }
    }
}

pub struct IPCManager {
    queues: UnsafeCell<Vec<(u64, MessageQueue)>>,
}

unsafe impl Sync for IPCManager {}

impl IPCManager {
    pub const fn new() -> Self {
        IPCManager {
            queues: UnsafeCell::new(Vec::new()),
        }
    }

    pub fn init(&self) {
        unsafe {
            *self.queues.get() = Vec::new();
        }
    }

    pub fn create_queue(&self, pid: u64) -> Result<(), &'static str> {
        unsafe {
            let queues = &mut *self.queues.get();

            // Check if queue already exists
            if queues.iter().any(|(q_pid, _)| *q_pid == pid) {
                return Err("Queue already exists for this PID");
            }

            queues.push((pid, MessageQueue::new(MAX_QUEUE_LENGTH)));
            Ok(())
        }
    }

    pub fn remove_queue(&self, pid: u64) -> Result<(), &'static str> {
        unsafe {
            let queues = &mut *self.queues.get();

            if let Some(index) = queues.iter().position(|(q_pid, _)| *q_pid == pid) {
                queues.remove(index);
                Ok(())
            } else {
                Err("Queue not found")
            }
        }
    }

    pub fn send_message(
        &self,
        receiver: u64,
        data: &[u8],
        msg_type: u32,
    ) -> Result<(), &'static str> {
        unsafe {
            let queues = &mut *self.queues.get();

            // Find receiver's queue
            if let Some((_, queue)) = queues.iter_mut().find(|(pid, _)| *pid == receiver) {
                // For now, use sender PID 0 (kernel)
                let message = Message::new(0, receiver, data, msg_type);
                queue.send(message)
            } else {
                Err("Receiver queue not found")
            }
        }
    }

    pub fn receive_message(
        &self,
        receiver: u64,
        buffer: *mut u8,
        buffer_size: usize,
        msg_type: u32,
    ) -> Result<usize, &'static str> {
        unsafe {
            let queues = &mut *self.queues.get();

            // Find receiver's queue
            if let Some((_, queue)) = queues.iter_mut().find(|(pid, _)| *pid == receiver) {
                if let Some(message) = queue.receive() {
                    // Check message type filter
                    if msg_type != 0 && message.msg_type != msg_type {
                        // Wrong message type, put it back
                        queue.send(message)?;
                        return Err("No message of requested type");
                    }

                    // Check buffer size
                    if message.size() > buffer_size {
                        return Err("Buffer too small");
                    }

                    // Copy message to buffer
                    core::ptr::copy_nonoverlapping(message.data.as_ptr(), buffer, message.size());

                    Ok(message.size())
                } else {
                    Err("No messages in queue")
                }
            } else {
                Err("Receiver queue not found")
            }
        }
    }

    pub fn peek_message(&self, receiver: u64) -> Option<&'static Message> {
        unsafe {
            let queues = &*self.queues.get();

            if let Some((_, queue)) = queues.iter().find(|(pid, _)| *pid == receiver) {
                queue.peek()
            } else {
                None
            }
        }
    }

    pub fn has_messages(&self, receiver: u64) -> bool {
        unsafe {
            let queues = &*self.queues.get();

            if let Some((_, queue)) = queues.iter().find(|(pid, _)| *pid == receiver) {
                !queue.is_empty()
            } else {
                false
            }
        }
    }

    pub fn queue_length(&self, receiver: u64) -> usize {
        unsafe {
            let queues = &*self.queues.get();

            if let Some((_, queue)) = queues.iter().find(|(pid, _)| *pid == receiver) {
                queue.len()
            } else {
                0
            }
        }
    }
}

pub static IPC: IPCManager = IPCManager::new();
