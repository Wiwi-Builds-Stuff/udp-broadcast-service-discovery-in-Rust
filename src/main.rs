use udp_broadcast_service_discovery::{client::Client, service::Service};
fn main() {
    let client = Client::new(5552);
    
    let server = Service::new();

    //diffusion de la recherche 
    client.broadcast("192.168.1.255:5684");

    let listener = server.listener().unwrap();
    let (message, src) = listener; 

    

    server.handle_message((message,src)).unwrap();
    
    match client.listener(){
        Ok(_) => (),
        Err(e) if e.kind() == std::io::ErrorKind::WouldBlock =>  {
            println!("timeout, no response received")
        }
        Err(_) => println!("Something went wrong")
    }

}
