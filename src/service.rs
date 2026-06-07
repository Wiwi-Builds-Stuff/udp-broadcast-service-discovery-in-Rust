use crate::{Infos, Response};
use std::{error::Error, net::UdpSocket, time::Duration};

pub struct Service {
    pub socket: UdpSocket,
}

impl Default for Service {
    fn default() -> Self {
        Self::new()
    }
}
impl Service {
    /// cette fonction crée un service qui écoute directement sur le port 5684, car c'est par lui
    /// que se fera la diffusion UDP
    pub fn new() -> Service {
        let addr = "0.0.0.0:5684";
        let socket = UdpSocket::bind(addr).expect("conflit sur le port");
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("failed setting read_timeout");
        socket
            .set_broadcast(true)
            .expect("setting broadcast failed");
        Service { socket }
    }

    //pub fn handle_message(&self) -> Result<Infos, ServiceError>{
    pub fn listen(&self) -> Result<(Infos, std::net::SocketAddr), Box<dyn Error>> {
        self.socket.set_broadcast(true)?;
        let mut buf: [u8; 2048] = [0; 2048];
        let (n, addr) = self.socket.recv_from(&mut buf)?;

        let filled_buf = &mut buf[..n];
        let message = String::from_utf8(filled_buf.to_vec())?;
        let message: Infos = serde_json::from_str(message.as_str())?;
        println!("server received message from {addr:?}: {}", message.message);
        Ok((message, addr))
    }

    pub fn handle_message(
        &self,
        (message, addr): (Infos, std::net::SocketAddr),
    ) -> std::io::Result<()> {
        if message.requested_service == "stratus" {
            let response = Response {
                message: String::from("stratus service available"),
            };
            let informations =
                serde_json::to_string(&response).expect("json pasing of message failed");

            let buf = informations.as_bytes();
            self.socket.send_to(buf, addr)?;
        }
        Ok(())
    }
}
