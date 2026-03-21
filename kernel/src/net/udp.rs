use crate::net::{NetworkError, ip};

#[repr(C, packed)]
pub struct UdpHeader {
    pub src_port: u16,
    pub dst_port: u16,
    pub length: u16,
    pub checksum: u16,
}

impl UdpHeader {
    pub fn new(src_port: u16, dst_port: u16, payload_len: u16) -> Self {
        Self {
            src_port: src_port.to_be(),
            dst_port: dst_port.to_be(),
            length: (8 + payload_len).to_be(),
            checksum: 0,
        }
    }
    
    pub fn from_bytes(data: &[u8]) -> Result<(&Self, &[u8]), NetworkError> {
        if data.len() < 8 {
            return Err(NetworkError::InvalidPacket);
        }
        
        let header = unsafe { &*(data.as_ptr() as *const UdpHeader) };
        let payload = &data[8..];
        
        Ok((header, payload))
    }
    
    pub fn to_bytes(&self) -> [u8; 8] {
        let mut bytes = [0u8; 8];
        
        bytes[0..2].copy_from_slice(&self.src_port.to_be_bytes());
        bytes[2..4].copy_from_slice(&self.dst_port.to_be_bytes());
        bytes[4..6].copy_from_slice(&self.length.to_be_bytes());
        bytes[6..8].copy_from_slice(&self.checksum.to_be_bytes());
        
        bytes
    }
    
    pub fn src_port(&self) -> u16 {
        u16::from_be(self.src_port)
    }
    
    pub fn dst_port(&self) -> u16 {
        u16::from_be(self.dst_port)
    }
    
    pub fn length(&self) -> u16 {
        u16::from_be(self.length)
    }
}

pub struct UdpPacket {
    pub header: UdpHeader,
    pub payload: Vec<u8>,
}

impl UdpPacket {
    pub fn new(src_port: u16, dst_port: u16, payload: Vec<u8>) -> Self {
        let header = UdpHeader::new(src_port, dst_port, payload.len() as u16);
        
        Self {
            header,
            payload,
        }
    }
    
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(8 + self.payload.len());
        bytes.extend_from_slice(&self.header.to_bytes());
        bytes.extend_from_slice(&self.payload);
        bytes
    }
    
    pub fn from_bytes(data: &[u8]) -> Result<Self, NetworkError> {
        let (header, payload) = UdpHeader::from_bytes(data)?;
        
        Ok(Self {
            header: UdpHeader {
                src_port: header.src_port,
                dst_port: header.dst_port,
                length: header.length,
                checksum: header.checksum,
            },
            payload: payload.to_vec(),
        })
    }
    
    pub fn encapsulate_in_ip(&self, src_ip: [u8; 4], dst_ip: [u8; 4]) -> ip::Ipv4Packet {
        let udp_bytes = self.to_bytes();
        ip::Ipv4Packet::new(src_ip, dst_ip, ip::IPPROTO_UDP, udp_bytes)
    }
}

pub struct UdpSocket {
    pub local_ip: [u8; 4],
    pub local_port: u16,
    pub recv_buffer: Vec<UdpPacket>,
}

impl UdpSocket {
    pub fn new(local_ip: [u8; 4], local_port: u16) -> Self {
        Self {
            local_ip,
            local_port,
            recv_buffer: Vec::new(),
        }
    }
    
    pub fn send(&self, dst_ip: [u8; 4], dst_port: u16, data: &[u8]) -> UdpPacket {
        UdpPacket::new(self.local_port, dst_port, data.to_vec())
    }
    
    pub fn receive(&mut self, buffer: &mut [u8]) -> Result<(usize, [u8; 4], u16), NetworkError> {
        if self.recv_buffer.is_empty() {
            return Err(NetworkError::WouldBlock);
        }
        
        let packet = self.recv_buffer.remove(0);
        let bytes_to_copy = buffer.len().min(packet.payload.len());
        
        buffer[..bytes_to_copy].copy_from_slice(&packet.payload[..bytes_to_copy]);
        
        Ok((bytes_to_copy, [0, 0, 0, 0], packet.header.src_port()))
    }
    
    pub fn handle_packet(&mut self, packet: &UdpPacket, src_ip: [u8; 4]) {
        if packet.header.dst_port() == self.local_port {
            self.recv_buffer.push(UdpPacket {
                header: UdpHeader {
                    src_port: packet.header.src_port,
                    dst_port: packet.header.dst_port,
                    length: packet.header.length,
                    checksum: packet.header.checksum,
                },
                payload: packet.payload.clone(),
            });
        }
    }
}

pub fn handle_udp_packet(packet: &UdpPacket, src_ip: [u8; 4], dst_ip: [u8; 4]) {
    info!("UDP packet from {}:{} to {}:{} ({} bytes)",
          ip::ip_to_string(&src_ip),
          packet.header.src_port(),
          ip::ip_to_string(&dst_ip),
          packet.header.dst_port(),
          packet.payload.len());
}