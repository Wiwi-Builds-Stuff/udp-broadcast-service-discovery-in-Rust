use udp_broadcast_service_discovery::{client::Client, service::Service};
fn main() {
    let client = Client::new(5552);

    let server = Service::new();

    //diffusion de la recherche par le client
    client.broadcast("192.168.1.255:5684");

    //Le serveur reçoit la diffusion
    let listener = server.listen().unwrap();
    let (message, src) = listener;
    
    //Le serveur renvoie une réponse à la source si le message lui était bien destiné
    server.handle_message((message, src)).unwrap();

    //Le client reçoit la réponse du seveur
    match client.listen() {
        Ok(_) => (),
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
            println!("timeout, no response received")
        }
        Err(_) => println!("Something went wrong"),
    }
}
