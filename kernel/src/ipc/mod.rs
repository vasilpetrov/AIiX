use spin::Mutex;
use crate::proc::Process;

pub mod message;
pub mod channel;

static IPC_MANAGER: Mutex<IpcManager> = Mutex::new(IpcManager::new());

struct IpcManager {
    channels: [Option<channel::Channel>; 64],
    next_channel_id: u32,
}

impl IpcManager {
    const fn new() -> Self {
        Self {
            channels: [const { None }; 64],
            next_channel_id: 1,
        }
    }
    
    fn create_channel(&mut self, sender: u64, receiver: u64) -> Option<u32> {
        let id = self.next_channel_id;
        self.next_channel_id += 1;
        
        for slot in &mut self.channels {
            if slot.is_none() {
                *slot = Some(channel::Channel::new(id, sender, receiver));
                return Some(id);
            }
        }
        
        None
    }
    
    fn get_channel(&mut self, id: u32) -> Option<&mut channel::Channel> {
        self.channels.iter_mut()
            .find(|c| c.as_ref().map(|ch| ch.id == id).unwrap_or(false))
            .and_then(|c| c.as_mut())
    }
    
    fn send_message(&mut self, channel_id: u32, msg: message::Message) -> Result<(), IpcError> {
        let channel = self.get_channel(channel_id).ok_or(IpcError::ChannelNotFound)?;
        channel.send(msg)
    }
    
    fn receive_message(&mut self, channel_id: u32) -> Result<message::Message, IpcError> {
        let channel = self.get_channel(channel_id).ok_or(IpcError::ChannelNotFound)?;
        channel.receive()
    }
}

#[derive(Debug)]
pub enum IpcError {
    ChannelNotFound,
    ChannelFull,
    ChannelEmpty,
    PermissionDenied,
}

pub fn init() {
    info!("IPC system initialized");
}

pub fn create_channel(sender: u64, receiver: u64) -> Option<u32> {
    IPC_MANAGER.lock().create_channel(sender, receiver)
}

pub fn send_message(channel_id: u32, msg: message::Message) -> Result<(), IpcError> {
    IPC_MANAGER.lock().send_message(channel_id, msg)
}

pub fn receive_message(channel_id: u32) -> Result<message::Message, IpcError> {
    IPC_MANAGER.lock().receive_message(channel_id)
}