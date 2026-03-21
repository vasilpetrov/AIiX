use crate::net::NetworkError;

pub const ETHERTYPE_IP: u16 = 0x0800;
pub const ETHERTYPE_ARP: u16 = 0x0806;
pub const ETHERTYPE_IPV6: u16 = 0x86DD;

#[repr(C, packed)]
pub struct EthernetHeader {
    pub dst_mac: [u8; 6],
    pub src_mac: [u8; 6],
    pub ethertype: u16,
}

impl EthernetHeader {
    pub fn new(dst_mac: [u8; 6], src_mac: [u8; 6], ethertype: u16) -> Self {
        Self {
            dst_mac,
            src_mac,
            ethertype: ethertype.to_be(),
        }
    }
    
    pub fn from_bytes(data: &[u8]) -> Result<(&Self, &[u8]), NetworkError> {
        if data.len() < 14 {
            return Err(NetworkError::InvalidPacket);
        }
        
        let header = unsafe { &*(data.as_ptr() as *const EthernetHeader) };
        let payload = &data[14..];
        
        Ok((header, payload))
    }
    
    pub fn to_bytes(&self) -> [u8; 14] {
        let mut bytes = [0u8; 14];
        
        bytes[0..6].copy_from_slice(&self.dst_mac);
        bytes[6..12].copy_from_slice(&self.src_mac);
        bytes[12..14].copy_from_slice(&self.ethertype.to_be_bytes());
        
        bytes
    }
    
    pub fn ethertype(&self) -> u16 {
        u16::from_be(self.ethertype)
    }
}

pub struct EthernetFrame {
    pub header: EthernetHeader,
    pub payload: Vec<u8>,
}

impl EthernetFrame {
    pub fn new(dst_mac: [u8; 6], src_mac: [u8; 6], ethertype: u16, payload: Vec<u8>) -> Self {
        Self {
            header: EthernetHeader::new(dst_mac, src_mac, ethertype),
            payload,
        }
    }
    
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(14 + self.payload.len());
        bytes.extend_from_slice(&self.header.to_bytes());
        bytes.extend_from_slice(&self.payload);
        bytes
    }
    
    pub fn from_bytes(data: &[u8]) -> Result<Self, NetworkError> {
        let (header, payload) = EthernetHeader::from_bytes(data)?;
        
        Ok(Self {
            header: EthernetHeader {
                dst_mac: header.dst_mac,
                src_mac: header.src_mac,
                ethertype: header.ethertype,
            },
            payload: payload.to_vec(),
        })
    }
}

pub fn mac_to_string(mac: &[u8; 6]) -> String {
    format!("{:02x}:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}",
            mac[0], mac[1], mac[2], mac[3], mac[4], mac[5])
}

pub fn string_to_mac(s: &str) -> Result<[u8; 6], NetworkError> {
    let parts: Vec<&str> = s.split(':').collect();
    
    if parts.len() != 6 {
        return Err(NetworkError::InvalidPacket);
    }
    
    let mut mac = [0u8; 6];
    
    for (i, part) in parts.iter().enumerate() {
        mac[i] = u8::from_str_radix(part, 16)
            .map_err(|_| NetworkError::InvalidPacket)?;
    }
    
    Ok(mac)
}

pub const BROADCAST_MAC: [u8; 6] = [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];