use spin::Mutex;
use crate::ipc::{message::Message, IpcError};

const CHANNEL_CAPACITY: usize = 16;

pub struct Channel {
    pub id: u32,
    pub sender: u64,
    pub receiver: u64,
    queue: Mutex<MessageQueue>,
}

struct MessageQueue {
    messages: [Option<Message>; CHANNEL_CAPACITY],
    head: usize,
    tail: usize,
    count: usize,
}

impl MessageQueue {
    const fn new() -> Self {
        Self {
            messages: [const { None }; CHANNEL_CAPACITY],
            head: 0,
            tail: 0,
            count: 0,
        }
    }
    
    fn enqueue(&mut self, msg: Message) -> Result<(), IpcError> {
        if self.count >= CHANNEL_CAPACITY {
            return Err(IpcError::ChannelFull);
        }
        
        self.messages[self.tail] = Some(msg);
        self.tail = (self.tail + 1) % CHANNEL_CAPACITY;
        self.count += 1;
        Ok(())
    }
    
    fn dequeue(&mut self) -> Result<Message, IpcError> {
        if self.count == 0 {
            return Err(IpcError::ChannelEmpty);
        }
        
        let msg = self.messages[self.head].take().unwrap();
        self.head = (self.head + 1) % CHANNEL_CAPACITY;
        self.count -= 1;
        Ok(msg)
    }
    
    fn is_empty(&self) -> bool {
        self.count == 0
    }
    
    fn is_full(&self) -> bool {
        self.count >= CHANNEL_CAPACITY
    }
}

impl Channel {
    pub fn new(id: u32, sender: u64, receiver: u64) -> Self {
        Self {
            id,
            sender,
            receiver,
            queue: Mutex::new(MessageQueue::new()),
        }
    }
    
    pub fn send(&self, msg: Message) -> Result<(), IpcError> {
        if msg.sender != self.sender {
            return Err(IpcError::PermissionDenied);
        }
        
        let mut queue = self.queue.lock();
        queue.enqueue(msg)
    }
    
    pub fn receive(&self) -> Result<Message, IpcError> {
        let mut queue = self.queue.lock();
        queue.dequeue()
    }
    
    pub fn is_empty(&self) -> bool {
        self.queue.lock().is_empty()
    }
    
    pub fn is_full(&self) -> bool {
        self.queue.lock().is_full()
    }
}