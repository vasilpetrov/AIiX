#[repr(C)]
#[derive(Clone, Copy)]
pub struct Message {
    pub sender: u64,
    pub receiver: u64,
    pub message_type: MessageType,
    pub data: [u64; 4],
    pub capabilities: u64,
}

#[repr(u32)]
#[derive(Clone, Copy, Debug)]
pub enum MessageType {
    Data = 0,
    Capability = 1,
    Notification = 2,
    Error = 3,
}

impl Message {
    pub const fn new(sender: u64, receiver: u64, message_type: MessageType) -> Self {
        Self {
            sender,
            receiver,
            message_type,
            data: [0; 4],
            capabilities: 0,
        }
    }
    
    pub fn with_data(mut self, data: [u64; 4]) -> Self {
        self.data = data;
        self
    }
    
    pub fn with_capabilities(mut self, capabilities: u64) -> Self {
        self.capabilities = capabilities;
        self
    }
}