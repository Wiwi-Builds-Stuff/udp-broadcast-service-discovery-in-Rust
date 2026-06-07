use crate::{DEFAULT_BROADCAST_ADDR, Infos, Response};
use std::{net::UdpSocket, time::Duration};

pub struct Client {
    pub socket: UdpSocket,
}

impl Client {
    ///Crée un nouveau client à l'adresse 0.0.0.0 et au port spécifié passé en argument
    pub fn new(port: usize) -> Client {
        let addr = format!("0.0.0.0:{port}");
        let socket = UdpSocket::bind(addr).expect("conflit sur le port");
        socket
            .set_read_timeout(Some(Duration::from_secs(5)))
            .expect("failed setting read_timeout");
        socket
            .set_broadcast(true)
            .expect("setting broadcast failed");
        Client { socket }
    }

    ///Diffuse un message sur le port 5684 de l'adresse 255.255.255.255
    pub fn broadcast(&self, broadcast_addr: &str) {
        //les informations à diffuser
        let informations = Infos {
            requested_service: "stratus".to_string(),
            adress: format!("{:?}", &self.socket.local_addr()),
            message: String::from("Looking for a stratus service"),
        };

        let informations =
            serde_json::to_string(&informations).expect("json pasing of message failed");

        let buf = informations.as_bytes();

        match self.socket.send_to(buf, broadcast_addr) {
            Ok(_) => println!("Connecting for broadcasting to {broadcast_addr}"),
            Err(_) => {
                println!("couldn't broadcast to {broadcast_addr}");
                println!("broadcasting to default address: {DEFAULT_BROADCAST_ADDR}");
                self.socket
                    .send_to(buf, DEFAULT_BROADCAST_ADDR)
                    .expect("broadcasting failed on default");
            }
        };

        println!("Broadcasting request for a stratus service");
    }

    pub fn listen(&self) -> std::io::Result<(Response, std::net::SocketAddr)> {
        self.socket.set_broadcast(true)?;
        let mut buf: [u8; 2048] = [0; 2048];
        let (n, addr) = self.socket.recv_from(&mut buf)?;
        let filled_buf = &mut buf[..n];
        let message = String::from_utf8(filled_buf.to_vec()).unwrap_or_default();
        let response: Response = serde_json::from_str(message.as_str())?;
        println!(
            "client received response from {addr:?}: {}",
            response.message
        );
        Ok((response, addr))
    }
}
