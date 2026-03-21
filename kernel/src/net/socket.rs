use spin::Mutex;
use crate::net::{NetworkError, tcp, udp, ip};

pub enum SocketType {
    Stream,
    Datagram,
    Raw,
}

pub enum SocketProtocol {
    Tcp,
    Udp,
    Raw(u8),
}

pub struct Socket {
    pub socket_type: SocketType,
    pub protocol: SocketProtocol,
    pub local_ip: [u8; 4],
    pub local_port: u16,
    pub remote_ip: Option<[u8; 4]>,
    pub remote_port: Option<u16>,
    pub tcp_connection: Option<usize>,
    pub udp_socket: Option<udp::UdpSocket>,
    pub recv_buffer: Vec<u8>,
    pub send_buffer: Vec<u8>,
}

impl Socket {
    pub fn new(socket_type: SocketType, protocol: SocketProtocol) -> Self {
        Self {
            socket_type,
            protocol,
            local_ip: [0, 0, 0, 0],
            local_port: 0,
            remote_ip: None,
            remote_port: None,
            tcp_connection: None,
            udp_socket: None,
            recv_buffer: Vec::new(),
            send_buffer: Vec::new(),
        }
    }
    
    pub fn bind(&mut self, ip: [u8; 4], port: u16) -> Result<(), NetworkError> {
        self.local_ip = ip;
        self.local_port = port;
        
        match self.protocol {
            SocketProtocol::Udp => {
                self.udp_socket = Some(udp::UdpSocket::new(ip, port));
            }
            _ => {}
        }
        
        Ok(())
    }
    
    pub fn connect(&mut self, ip: [u8; 4], port: u16) -> Result<(), NetworkError> {
        self.remote_ip = Some(ip);
        self.remote_port = Some(port);
        
        match self.protocol {
            SocketProtocol::Tcp => {
                let connection_id = tcp::create_connection(
                    self.local_ip,
                    self.local_port,
                    ip,
                    port,
                )?;
                
                self.tcp_connection = Some(connection_id);
                
                if let Some(connection) = tcp::get_connection(connection_id) {
                    let syn_packet = connection.connect()?;
                    
                    let ip_packet = syn_packet.encapsulate_in_ip(self.local_ip, ip);
                    let ethernet_frame = ip_packet.encapsulate_in_ethernet(
                        [0, 0, 0, 0, 0, 0],
                        [0, 0, 0, 0, 0, 0],
                    );
                    
                    self.send_buffer.extend_from_slice(&ethernet_frame.to_bytes());
                }
            }
            SocketProtocol::Udp => {
                if let Some(ref mut udp_sock) = self.udp_socket {
                    let packet = udp_sock.send(ip, port, &[]);
                    let ip_packet = packet.encapsulate_in_ip(self.local_ip, ip);
                    let ethernet_frame = ip_packet.encapsulate_in_ethernet(
                        [0, 0, 0, 0, 0, 0],
                        [0, 0, 0, 0, 0, 0],
                    );
                    
                    self.send_buffer.extend_from_slice(&ethernet_frame.to_bytes());
                }
            }
            _ => return Err(NetworkError::ConnectionRefused),
        }
        
        Ok(())
    }
    
    pub fn send(&mut self, data: &[u8]) -> Result<usize, NetworkError> {
        match self.protocol {
            SocketProtocol::Tcp => {
                if let Some(connection_id) = self.tcp_connection {
                    if let Some(mut connection) = tcp::get_connection(connection_id) {
                        let tcp_packet = connection.send(data)?;
                        
                        if let Some(remote_ip) = self.remote_ip {
                            let ip_packet = tcp_packet.encapsulate_in_ip(self.local_ip, remote_ip);
                            let ethernet_frame = ip_packet.encapsulate_in_ethernet(
                                [0, 0, 0, 0, 0, 0],
                                [0, 0, 0, 0, 0, 0],
                            );
                            
                            self.send_buffer.extend_from_slice(&ethernet_frame.to_bytes());
                            return Ok(data.len());
                        }
                    }
                }
            }
            SocketProtocol::Udp => {
                if let (Some(remote_ip), Some(remote_port)) = (self.remote_ip, self.remote_port) {
                    if let Some(ref mut udp_sock) = self.udp_socket {
                        let packet = udp_sock.send(remote_ip, remote_port, data);
                        let ip_packet = packet.encapsulate_in_ip(self.local_ip, remote_ip);
                        let ethernet_frame = ip_packet.encapsulate_in_ethernet(
                            [0, 0, 0, 0, 0, 0],
                            [0, 0, 0, 0, 0, 0],
                        );
                        
                        self.send_buffer.extend_from_slice(&ethernet_frame.to_bytes());
                        return Ok(data.len());
                    }
                }
            }
            _ => {}
        }
        
        Err(NetworkError::ConnectionReset)
    }
    
    pub fn receive(&mut self, buffer: &mut [u8]) -> Result<usize, NetworkError> {
        if !self.recv_buffer.is_empty() {
            let bytes_to_copy = buffer.len().min(self.recv_buffer.len());
            buffer[..bytes_to_copy].copy_from_slice(&self.recv_buffer[..bytes_to_copy]);
            self.recv_buffer.drain(..bytes_to_copy);
            return Ok(bytes_to_copy);
        }
        
        match self.protocol {
            SocketProtocol::Tcp => {
                if let Some(connection_id) = self.tcp_connection {
                    if let Some(mut connection) = tcp::get_connection(connection_id) {
                        return connection.receive(buffer);
                    }
                }
            }
            SocketProtocol::Udp => {
                if let Some(ref mut udp_sock) = self.udp_socket {
                    let mut temp_buffer = vec![0u8; buffer.len()];
                    match udp_sock.receive(&mut temp_buffer) {
                        Ok((size, _, _)) => {
                            buffer[..size].copy_from_slice(&temp_buffer[..size]);
                            return Ok(size);
                        }
                        Err(e) => return Err(e),
                    }
                }
            }
            _ => {}
        }
        
        Err(NetworkError::WouldBlock)
    }
    
    pub fn close(&mut self) -> Result<(), NetworkError> {
        match self.protocol {
            SocketProtocol::Tcp => {
                if let Some(connection_id) = self.tcp_connection {
                    if let Some(mut connection) = tcp::get_connection(connection_id) {
                        let fin_packet = connection.close()?;
                        
                        if let Some(remote_ip) = self.remote_ip {
                            let ip_packet = fin_packet.encapsulate_in_ip(self.local_ip, remote_ip);
                            let ethernet_frame = ip_packet.encapsulate_in_ethernet(
                                [0, 0, 0, 0, 0, 0],
                                [0, 0, 0, 0, 0, 0],
                            );
                            
                            self.send_buffer.extend_from_slice(&ethernet_frame.to_bytes());
                        }
                    }
                }
            }
            _ => {}
        }
        
        Ok(())
    }
}

static SOCKETS: Mutex<Vec<Socket>> = Mutex::new(Vec::new());

pub fn init() {
    info!("Socket layer initialized");
}

pub fn create_socket(socket_type: SocketType, protocol: SocketProtocol) -> Result<usize, NetworkError> {
    let mut sockets = SOCKETS.lock();
    let socket = Socket::new(socket_type, protocol);
    sockets.push(socket);
    Ok(sockets.len() - 1)
}

pub fn get_socket(index: usize) -> Option<Socket> {
    let sockets = SOCKETS.lock();
    sockets.get(index).cloned()
}

pub fn bind_socket(index: usize, ip: [u8; 4], port: u16) -> Result<(), NetworkError> {
    let mut sockets = SOCKETS.lock();
    if let Some(socket) = sockets.get_mut(index) {
        socket.bind(ip, port)
    } else {
        Err(NetworkError::ConnectionRefused)
    }
}

pub fn connect_socket(index: usize, ip: [u8; 4], port: u16) -> Result<(), NetworkError> {
    let mut sockets = SOCKETS.lock();
    if let Some(socket) = sockets.get_mut(index) {
        socket.connect(ip, port)
    } else {
        Err(NetworkError::ConnectionRefused)
    }
}

pub fn send_socket(index: usize, data: &[u8]) -> Result<usize, NetworkError> {
    let mut sockets = SOCKETS.lock();
    if let Some(socket) = sockets.get_mut(index) {
        socket.send(data)
    } else {
        Err(NetworkError::ConnectionRefused)
    }
}

pub fn receive_socket(index: usize, buffer: &mut [u8]) -> Result<usize, NetworkError> {
    let mut sockets = SOCKETS.lock();
    if let Some(socket) = sockets.get_mut(index) {
        socket.receive(buffer)
    } else {
        Err(NetworkError::ConnectionRefused)
    }
}

pub fn close_socket(index: usize) -> Result<(), NetworkError> {
    let mut sockets = SOCKETS.lock();
    if let Some(socket) = sockets.get_mut(index) {
        socket.close()
    } else {
        Err(NetworkError::ConnectionRefused)
    }
}