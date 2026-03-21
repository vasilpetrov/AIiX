use crate::net::{NetworkError, ethernet};

pub const IPPROTO_ICMP: u8 = 1;
pub const IPPROTO_TCP: u8 = 6;
pub const IPPROTO_UDP: u8 = 17;

#[repr(C, packed)]
pub struct Ipv4Header {
    pub version_ihl: u8,
    pub dscp_ecn: u8,
    pub total_length: u16,
    pub identification: u16,
    pub flags_fragment_offset: u16,
    pub ttl: u8,
    pub protocol: u8,
    pub header_checksum: u16,
    pub src_addr: [u8; 4],
    pub dst_addr: [u8; 4],
}

impl Ipv4Header {
    pub fn new(src_addr: [u8; 4], dst_addr: [u8; 4], protocol: u8, payload_len: u16) -> Self {
        let total_length = 20 + payload_len;
        
        Self {
            version_ihl: 0x45,
            dscp_ecn: 0,
            total_length: total_length.to_be(),
            identification: 0,
            flags_fragment_offset: 0,
            ttl: 64,
            protocol,
            header_checksum: 0,
            src_addr,
            dst_addr,
        }
    }
    
    pub fn from_bytes(data: &[u8]) -> Result<(&Self, &[u8]), NetworkError> {
        if data.len() < 20 {
            return Err(NetworkError::InvalidPacket);
        }
        
        let header = unsafe { &*(data.as_ptr() as *const Ipv4Header) };
        let ihl = (header.version_ihl & 0x0F) as usize * 4;
        
        if data.len() < ihl {
            return Err(NetworkError::InvalidPacket);
        }
        
        let payload = &data[ihl..];
        Ok((header, payload))
    }
    
    pub fn to_bytes(&self) -> [u8; 20] {
        let mut bytes = [0u8; 20];
        
        bytes[0] = self.version_ihl;
        bytes[1] = self.dscp_ecn;
        bytes[2..4].copy_from_slice(&self.total_length.to_be_bytes());
        bytes[4..6].copy_from_slice(&self.identification.to_be_bytes());
        bytes[6..8].copy_from_slice(&self.flags_fragment_offset.to_be_bytes());
        bytes[8] = self.ttl;
        bytes[9] = self.protocol;
        bytes[10..12].copy_from_slice(&self.header_checksum.to_be_bytes());
        bytes[12..16].copy_from_slice(&self.src_addr);
        bytes[16..20].copy_from_slice(&self.dst_addr);
        
        bytes
    }
    
    pub fn total_length(&self) -> u16 {
        u16::from_be(self.total_length)
    }
    
    pub fn calculate_checksum(&self) -> u16 {
        let mut sum: u32 = 0;
        let bytes = self.to_bytes();
        
        for i in (0..20).step_by(2) {
            if i != 10 {
                let word = ((bytes[i] as u32) << 8) | (bytes[i + 1] as u32);
                sum += word;
            }
        }
        
        while sum >> 16 != 0 {
            sum = (sum & 0xFFFF) + (sum >> 16);
        }
        
        !sum as u16
    }
    
    pub fn verify_checksum(&self) -> bool {
        self.calculate_checksum() == 0
    }
}

pub struct Ipv4Packet {
    pub header: Ipv4Header,
    pub payload: Vec<u8>,
}

impl Ipv4Packet {
    pub fn new(src_addr: [u8; 4], dst_addr: [u8; 4], protocol: u8, payload: Vec<u8>) -> Self {
        let header = Ipv4Header::new(src_addr, dst_addr, protocol, payload.len() as u16);
        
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
        let (header, payload) = Ipv4Header::from_bytes(data)?;
        
        Ok(Self {
            header: Ipv4Header {
                version_ihl: header.version_ihl,
                dscp_ecn: header.dscp_ecn,
                total_length: header.total_length,
                identification: header.identification,
                flags_fragment_offset: header.flags_fragment_offset,
                ttl: header.ttl,
                protocol: header.protocol,
                header_checksum: header.header_checksum,
                src_addr: header.src_addr,
                dst_addr: header.dst_addr,
            },
            payload: payload.to_vec(),
        })
    }
    
    pub fn encapsulate_in_ethernet(&self, src_mac: [u8; 6], dst_mac: [u8; 6]) -> ethernet::EthernetFrame {
        let ip_bytes = self.to_bytes();
        ethernet::EthernetFrame::new(dst_mac, src_mac, ethernet::ETHERTYPE_IP, ip_bytes)
    }
}

pub fn ip_to_string(ip: &[u8; 4]) -> String {
    format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
}

pub fn string_to_ip(s: &str) -> Result<[u8; 4], NetworkError> {
    let parts: Vec<&str> = s.split('.').collect();
    
    if parts.len() != 4 {
        return Err(NetworkError::InvalidPacket);
    }
    
    let mut ip = [0u8; 4];
    
    for (i, part) in parts.iter().enumerate() {
        ip[i] = part.parse()
            .map_err(|_| NetworkError::InvalidPacket)?;
    }
    
    Ok(ip)
}

pub const LOOPBACK_IP: [u8; 4] = [127, 0, 0, 1];
pub const BROADCAST_IP: [u8; 4] = [255, 255, 255, 255];