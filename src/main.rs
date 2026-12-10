use std::{
    sync::mpsc::{self, channel},
    thread::spawn,
};

use parity_ws as ws;
use ws::{Handler, Response};

struct Server {
    out: ws::Sender,
    tx: mpsc::Sender<ws::Sender>,
}

enum Event {
    Connect(ws::Sender),
    Disconnect(usize),
    Message(String),
}

impl Handler for Server {
    fn on_request(&mut self, req: &parity_ws::Request) -> parity_ws::Result<parity_ws::Response> {
        if req.resource() == "/" {
            let mut res = Response::new(301, "Moved Permanently", Vec::new());
            res.headers_mut().push((
                String::from("location"),
                Vec::from("https://github.com/snlxnet/relay"),
            ));

            Ok(res)
        } else {
            self.tx.send(self.out.clone()).expect("Thread error");
            Response::from_request(req)
        }
    }

    fn on_message(&mut self, msg: parity_ws::Message) -> parity_ws::Result<()> {
        dbg!(msg);
        Ok(())
    }
}

fn main() {
    println!("Starting...");
    let (tx, rx) = channel();

    spawn(move || {
        ws::listen("0.0.0.0:4000", |out| Server {
            out,
            tx: tx.clone(),
        })
        .expect("Listener on port 4000 failed")
    });

    loop {
        let client = rx.recv().unwrap();
        client.send(String::from("Hi"));
    }
}
