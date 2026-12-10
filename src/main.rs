use simple_websockets::{Event, Message};

fn main() {
    let event_hub = simple_websockets::launch(4000).expect("Can't get port 4000");

    loop {
        match event_hub.poll_event() {
            Event::Connect(id, client) => {
                println!("{} connected", id);
                client.send(Message::Text("Hello there".to_string()));
            }
            Event::Disconnect(id) => println!("{} connected", id),
            Event::Message(id, message) => println!("{} sent {:#?}", id, message),
        }
    }
}
