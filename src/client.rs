use std::net::{UdpSocket};
use crate::Infos;
use crate::DEFAULT_BROADCAST_ADDR;
pub struct Client {
    pub socket: UdpSocket,
}

impl Client {

    ///Crée un nouveau client
    pub fn new(port: usize) -> Client {
        let addr = format!("0.0.0.0:{port}");
        Client { socket: UdpSocket::bind(addr).expect("conflit sur le port") }
    }

    ///Diffuse un message sur le port 5684 de l'adresse 255.255.255.255
    pub fn broadcast(&self, broadcast_addr: &str) {
        self.socket.set_broadcast(true).expect("setting broadcast failed");
        println!("looking for a stratus service...");

        //les informations à diffuser
        let informations = Infos {
            requested_service: "stratus".to_string(),
            adress: String::from(format!("{:?}",&self.socket.local_addr())),
            message: String::from("Looking for a stratus service"),
        };

        let informations = serde_json::to_string(&informations).expect("json pasing of message failed");

        let buf = informations.as_bytes();

        match self.socket.send_to(buf, broadcast_addr) {
            Ok(_) => println!("Connecting for broadcasting to {broadcast_addr}"),
            Err(_) => {
                println!("couldn't broadcast to {broadcast_addr}");
                println!("broadcasting to to default address {DEFAULT_BROADCAST_ADDR}");
                self.socket.send_to(buf,DEFAULT_BROADCAST_ADDR).expect("broadcasting failed on default");
            }
        };
    }
}