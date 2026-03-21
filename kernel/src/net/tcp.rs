use spin::Mutex;
use crate::net::{NetworkError, ip};

pub const TCP_FIN: u8 = 0x01;
pub const TCP_SYN: u8 = 0x02;
pub const TCP_RST: u8 = 0x04;
pub const TCP_PSH: u8 = 0x08;
pub const TCP_ACK: u8 = 0x10;
pub const TCP_URG: u8 = 0x20;

#[repr(C, packed)]
pub struct TcpHeader {
    pub src_port: u16,
    pub dst_port: u16,
    pub sequence: u32,
    pub acknowledgment: u32,
    pub data_offset_reserved_flags: u16,
    pub window: u16,
    pub checksum: u16,
    pub urgent_pointer: u16,
}

impl TcpHeader {
    pub fn new(src_port: u16, dst_port: u16, sequence: u32, acknowledgment: u32, flags: u8) -> Self {
        let data_offset = 5u8 << 12;
        let flags = flags as u16;
        
        Self {
            src_port: src_port.to_be(),
            dst_port: dst_port.to_be(),
            sequence: sequence.to_be(),
            acknowledgment: acknowledgment.to_be(),
            data_offset_reserved_flags: (data_offset as u16) | flags,
            window: 0xFFFF,
            checksum: 0,
            urgent_pointer: 0,
        }
    }
    
    pub fn from_bytes(data: &[u8]) -> Result<(&Self, &[u8]), NetworkError> {
        if data.len() < 20 {
            return Err(NetworkError::InvalidPacket);
        }
        
        let header = unsafe { &*(data.as_ptr() as *const TcpHeader) };
        let data_offset = ((header.data_offset_reserved_flags >> 12) & 0x0F) as usize * 4;
        
        if data.len() < data_offset {
            return Err(NetworkError::InvalidPacket);
        }
        
        let payload = &data[data_offset..];
        Ok((header, payload))
    }
    
    pub fn to_bytes(&self) -> [u8; 20] {
        let mut bytes = [0u8; 20];
        
        bytes[0..2].copy_from_slice(&self.src_port.to_be_bytes());
        bytes[2..4].copy_from_slice(&self.dst_port.to_be_bytes());
        bytes[4..8].copy_from_slice(&self.sequence.to_be_bytes());
        bytes[8..12].copy_from_slice(&self.acknowledgment.to_be_bytes());
        bytes[12..14].copy_from_slice(&self.data_offset_reserved_flags.to_be_bytes());
        bytes[14..16].copy_from_slice(&self.window.to_be_bytes());
        bytes[16..18].copy_from_slice(&self.checksum.to_be_bytes());
        bytes[18..20].copy_from_slice(&self.urgent_pointer.to_be_bytes());
        
        bytes
    }
    
    pub fn src_port(&self) -> u16 {
        u16::from_be(self.src_port)
    }
    
    pub fn dst_port(&self) -> u16 {
        u16::from_be(self.dst_port)
    }
    
    pub fn sequence(&self) -> u32 {
        u32::from_be(self.sequence)
    }
    
    pub fn acknowledgment(&self) -> u32 {
        u32::from_be(self.acknowledgment)
    }
    
    pub fn flags(&self) -> u8 {
        (self.data_offset_reserved_flags & 0xFF) as u8
    }
    
    pub fn has_flag(&self, flag: u8) -> bool {
        self.flags() & flag != 0
    }
}

pub struct TcpPacket {
    pub header: TcpHeader,
    pub payload: Vec<u8>,
}

impl TcpPacket {
    pub fn new(src_port: u16, dst_port: u16, sequence: u32, acknowledgment: u32, flags: u8, payload: Vec<u8>) -> Self {
        let header = TcpHeader::new(src_port, dst_port, sequence, acknowledgment, flags);
        
        Self {
            header,
            payload,
        }
    }
    
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(20 + self.payload.len());
        bytes.extend_from_slice(&self.header.to_bytes());
        bytes.extend_from_slice(&self.payload);
        bytes
    }
    
    pub fn from_bytes(data: &[u8]) -> Result<Self, NetworkError> {
        let (header, payload) = TcpHeader::from_bytes(data)?;
        
        Ok(Self {
            header: TcpHeader {
                src_port: header.src_port,
                dst_port: header.dst_port,
                sequence: header.sequence,
                acknowledgment: header.acknowledgment,
                data_offset_reserved_flags: header.data_offset_reserved_flags,
                window: header.window,
                checksum: header.checksum,
                urgent_pointer: header.urgent_pointer,
            },
            payload: payload.to_vec(),
        })
    }
    
    pub fn encapsulate_in_ip(&self, src_ip: [u8; 4], dst_ip: [u8; 4]) -> ip::Ipv4Packet {
        let tcp_bytes = self.to_bytes();
        ip::Ipv4Packet::new(src_ip, dst_ip, ip::IPPROTO_TCP, tcp_bytes)
    }
}

pub enum TcpState {
    Closed,
    Listen,
    SynSent,
    SynReceived,
    Established,
    FinWait1,
    FinWait2,
    CloseWait,
    Closing,
    LastAck,
    TimeWait,
}

pub struct TcpConnection {
    pub local_ip: [u8; 4],
    pub local_port: u16,
    pub remote_ip: [u8; 4],
    pub remote_port: u16,
    pub state: TcpState,
    pub send_seq: u32,
    pub recv_seq: u32,
    pub send_window: u16,
    pub recv_window: u16,
    pub send_buffer: Vec<u8>,
    pub recv_buffer: Vec<u8>,
}

impl TcpConnection {
    pub fn new(local_ip: [u8; 4], local_port: u16, remote_ip: [u8; 4], remote_port: u16) -> Self {
        Self {
            local_ip,
            local_port,
            remote_ip,
            remote_port,
            state: TcpState::Closed,
            send_seq: 0,
            recv_seq: 0,
            send_window: 0xFFFF,
            recv_window: 0xFFFF,
            send_buffer: Vec::new(),
            recv_buffer: Vec::new(),
        }
    }
    
    pub fn connect(&mut self) -> Result<TcpPacket, NetworkError> {
        if !matches!(self.state, TcpState::Closed) {
            return Err(NetworkError::ConnectionRefused);
        }
        
        self.state = TcpState::SynSent;
        self.send_seq = 12345;
        
        let syn_packet = TcpPacket::new(
            self.local_port,
            self.remote_port,
            self.send_seq,
            0,
            TCP_SYN,
            Vec::new(),
        );
        
        self.send_seq += 1;
        Ok(syn_packet)
    }
    
    pub fn handle_packet(&mut self, packet: &TcpPacket) -> Result<Option<TcpPacket>, NetworkError> {
        match self.state {
            TcpState::SynSent => {
                if packet.header.has_flag(TCP_SYN) && packet.header.has_flag(TCP_ACK) {
                    if packet.header.acknowledgment() == self.send_seq {
                        self.state = TcpState::Established;
                        self.recv_seq = packet.header.sequence() + 1;
                        
                        let ack_packet = TcpPacket::new(
                            self.local_port,
                            self.remote_port,
                            self.send_seq,
                            self.recv_seq,
                            TCP_ACK,
                            Vec::new(),
                        );
                        
                        return Ok(Some(ack_packet));
                    }
                }
            }
            TcpState::Established => {
                if packet.header.has_flag(TCP_FIN) {
                    self.state = TcpState::CloseWait;
                    
                    let ack_packet = TcpPacket::new(
                        self.local_port,
                        self.remote_port,
                        self.send_seq,
                        packet.header.sequence() + 1,
                        TCP_ACK,
                        Vec::new(),
                    );
                    
                    return Ok(Some(ack_packet));
                } else if !packet.payload.is_empty() {
                    self.recv_buffer.extend_from_slice(&packet.payload);
                    self.recv_seq += packet.payload.len() as u32;
                    
                    let ack_packet = TcpPacket::new(
                        self.local_port,
                        self.remote_port,
                        self.send_seq,
                        self.recv_seq,
                        TCP_ACK,
                        Vec::new(),
                    );
                    
                    return Ok(Some(ack_packet));
                }
            }
            _ => {}
        }
        
        Ok(None)
    }
    
    pub fn send(&mut self, data: &[u8]) -> Result<TcpPacket, NetworkError> {
        if !matches!(self.state, TcpState::Established) {
            return Err(NetworkError::ConnectionReset);
        }
        
        let packet = TcpPacket::new(
            self.local_port,
            self.remote_port,
            self.send_seq,
            self.recv_seq,
            TCP_ACK | TCP_PSH,
            data.to_vec(),
        );
        
        self.send_seq += data.len() as u32;
        Ok(packet)
    }
    
    pub fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, NetworkError> {
        if self.recv_buffer.is_empty() {
            return Err(NetworkError::WouldBlock);
        }
        
        let bytes_to_copy = buffer.len().min(self.recv_buffer.len());
        buffer[..bytes_to_copy].copy_from_slice(&self.recv_buffer[..bytes_to_copy]);
        
        self.recv_buffer.drain(..bytes_to_copy);
        Ok(bytes_to_copy)
    }
    
    pub fn close(&mut self) -> Result<TcpPacket, NetworkError> {
        if matches!(self.state, TcpState::Closed) {
            return Err(NetworkError::ConnectionReset);
        }
        
        self.state = TcpState::FinWait1;
        
        let fin_packet = TcpPacket::new(
            self.local_port,
            self.remote_port,
            self.send_seq,
            self.recv_seq,
            TCP_FIN | TCP_ACK,
            Vec::new(),
        );
        
        self.send_seq += 1;
        Ok(fin_packet)
    }
}

static TCP_CONNECTIONS: Mutex<Vec<TcpConnection>> = Mutex::new(Vec::new());

pub fn init() {
    info!("TCP stack initialized");
}

pub fn create_connection(local_ip: [u8; 4], local_port: u16, remote_ip: [u8; 4], remote_port: u16) -> Result<usize, NetworkError> {
    let mut connections = TCP_CONNECTIONS.lock();
    let connection = TcpConnection::new(local_ip, local_port, remote_ip, remote_port);
    connections.push(connection);
    Ok(connections.len() - 1)
}

pub fn get_connection(index: usize) -> Option<TcpConnection> {
    let connections = TCP_CONNECTIONS.lock();
    connections.get(index).cloned()
}

pub fn handle_tcp_packet(packet: &TcpPacket, src_ip: [u8; 4], dst_ip: [u8; 4]) -> Result<Option<TcpPacket>, NetworkError> {
    let mut connections = TCP_CONNECTIONS.lock();
    
    for connection in connections.iter_mut() {
        if connection.local_ip == dst_ip && connection.local_port == packet.header.dst_port() {
            return connection.handle_packet(packet);
        }
    }
    
    Ok(None)
}