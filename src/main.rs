use udp_broadcast_service_discovery::{client::Client, service::Service};
fn main() {
    let client = Client::new(5552);
    
    let server = Service::new();

    client.broadcast("192.168.1.255");

    let message = server.handle_message().unwrap();

    println!("\n{:#?}", message);

}
