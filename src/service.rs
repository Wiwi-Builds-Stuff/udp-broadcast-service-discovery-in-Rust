use std::{
    net::UdpSocket,
    error::Error,
};
use crate::Infos;

pub struct Service {
    pub socket: UdpSocket,
}

impl Service {

    /// cette fonction crée un service qui écoute directement sur le port 5684, car c'est par lui
    /// que se fera la diffusion UDP
    pub fn new() -> Service {
        let addr = format!("0.0.0.0:5684");
        Service { socket: UdpSocket::bind(addr).expect("conflit sur le port") }
    }

    //pub fn handle_message(&self) -> Result<Infos, ServiceError>{
    pub fn handle_message(&self) -> Result<Infos, Box<dyn Error>> {
        self.socket.set_broadcast(true)?;
        let mut buf: [u8; 2048] = [0;2048];
        let (n, addr) = self.socket.recv_from(&mut buf)?;

        println!("\nmessage received from {:?}:", addr);
        let filled_buf = &mut buf[..n];
        let message = String::from_utf8(filled_buf.to_vec())?; 
        let message: Infos = serde_json::from_str(&message.as_str())?;
        Ok(message)
    }
}