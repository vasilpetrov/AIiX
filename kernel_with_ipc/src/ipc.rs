use core::cell::UnsafeCell;
use alloc::vec::Vec;
use alloc::collections::VecDeque;

pub const MAX_MESSAGE_SIZE: usize = 256;
pub const MAX_QUEUE_LENGTH: usize = 10;

#[derive(Debug, Clone)]
pub struct Message {
    pub sender: u64,      // PID of sender
    pub receiver: u64,    // PID of receiver
    pub data: Vec<u8>,    // Message data
    pub msg_type: u32,    // Message type (user-defined)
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
                return Err("Message queue full");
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
            let queue = &mut *self.queue.get();
            // This is unsafe but okay for our simple implementation
            queue.front().map(|m| &*(m as *const Message))
        }
    }
    
    pub fn is_empty(&self) -> bool {
        unsafe {
            (*self.queue.get()).is_empty()
        }
    }
    
    pub fn len(&self) -> usize {
        unsafe {
            (*self.queue.get()).len()
        }
    }
    
    pub fn clear(&self) {
        unsafe {
            (*self.queue.get()).clear();
        }
    }
}

pub struct IPCManager {
    // Map from PID to message queue
    queues: UnsafeCell<alloc::collections::BTreeMap<u64, MessageQueue>>,
}

unsafe impl Sync for IPCManager {}

impl IPCManager {
    pub const fn new() -> Self {
        IPCManager {
            queues: UnsafeCell::new(alloc::collections::BTreeMap::new()),
        }
    }
    
    pub fn init(&self) {
        unsafe {
            *self.queues.get() = alloc::collections::BTreeMap::new();
        }
    }
    
    pub fn create_queue(&self, pid: u64) -> Result<(), &'static str> {
        unsafe {
            let queues = &mut *self.queues.get();
            
            if queues.contains_key(&pid) {
                return Err("Queue already exists for this PID");
            }
            
            queues.insert(pid, MessageQueue::new(MAX_QUEUE_LENGTH));
            Ok(())
        }
    }
    
    pub fn remove_queue(&self, pid: u64) -> Result<(), &'static str> {
        unsafe {
            let queues = &mut *self.queues.get();
            
            if !queues.contains_key(&pid) {
                return Err("No queue exists for this PID");
            }
            
            queues.remove(&pid);
            Ok(())
        }
    }
    
    pub fn send_message(&self, sender: u64, receiver: u64, data: &[u8], msg_type: u32) -> Result<(), &'static str> {
        if data.len() > MAX_MESSAGE_SIZE {
            return Err("Message too large");
        }
        
        unsafe {
            let queues = &mut *self.queues.get();
            
            // Get receiver's queue
            let receiver_queue = queues.get_mut(&receiver)
                .ok_or("No message queue for receiver")?;
            
            // Create and send message
            let message = Message::new(sender, receiver, data, msg_type);
            receiver_queue.send(message)
        }
    }
    
    pub fn receive_message(&self, receiver: u64) -> Option<Message> {
        unsafe {
            let queues = &mut *self.queues.get();
            
            // Get receiver's queue
            if let Some(queue) = queues.get_mut(&receiver) {
                queue.receive()
            } else {
                None
            }
        }
    }
    
    pub fn peek_message(&self, receiver: u64) -> Option<&'static Message> {
        unsafe {
            let queues = &mut *self.queues.get();
            
            // Get receiver's queue
            if let Some(queue) = queues.get_mut(&receiver) {
                queue.peek()
            } else {
                None
            }
        }
    }
    
    pub fn has_messages(&self, receiver: u64) -> bool {
        unsafe {
            let queues = &mut *self.queues.get();
            
            if let Some(queue) = queues.get(&receiver) {
                !queue.is_empty()
            } else {
                false
            }
        }
    }
    
    pub fn queue_length(&self, receiver: u64) -> usize {
        unsafe {
            let queues = &mut *self.queues.get();
            
            if let Some(queue) = queues.get(&receiver) {
                queue.len()
            } else {
                0
            }
        }
    }
}

pub static IPC: IPCManager = IPCManager::new();