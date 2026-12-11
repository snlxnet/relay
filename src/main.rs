use std::{
    collections::HashMap,
    sync::mpsc::{self, channel},
    thread::spawn,
};

use colored::Colorize;
use parity_ws as ws;
use ws::{Builder, Handler, Response, Settings};

struct Server {
    out: ws::Sender,
    tx: mpsc::Sender<Event>,
    client_id: u32,
    doc_id: String,
}

#[derive(Debug)]
enum Event {
    Connect {
        client: ws::Sender,
        client_id: u32,
        doc_id: String,
    },
    Disconnect {
        client_id: u32,
        doc_id: String,
    },
    Message {
        client_id: u32,
        doc_id: String,
        body: String,
    },
}

#[derive(Debug)]
struct Doc {
    clients: HashMap<u32, ws::Sender>,
    body: String,
}

impl Server {
    pub fn new(out: ws::Sender, tx: mpsc::Sender<Event>) -> Self {
        Server {
            client_id: out.connection_id(),
            doc_id: String::new(),
            out,
            tx,
        }
    }
}

impl Handler for Server {
    fn on_request(&mut self, req: &parity_ws::Request) -> parity_ws::Result<parity_ws::Response> {
        let path = req.resource();
        self.doc_id = path.to_lowercase();

        match Response::from_request(req) {
            Ok(res) => {
                self.tx
                    .send(Event::Connect {
                        client: self.out.clone(),
                        client_id: self.client_id,
                        doc_id: self.doc_id.clone(),
                    })
                    .expect("Thread error");
                Ok(res)
            }
            Err(_) => {
                let mut res = Response::new(301, "Moved Permanently", Vec::new());
                res.headers_mut().push((
                    String::from("location"),
                    Vec::from("https://github.com/snlxnet/relay"),
                ));

                Ok(res)
            }
        }
    }

    fn on_message(&mut self, msg: parity_ws::Message) -> parity_ws::Result<()> {
        self.tx
            .send(Event::Message {
                client_id: self.client_id,
                doc_id: self.doc_id.clone(),
                body: msg.to_string(),
            })
            .expect("Thread error");
        Ok(())
    }

    fn on_close(&mut self, _code: parity_ws::CloseCode, _reason: &str) {
        self.tx
            .send(Event::Disconnect {
                client_id: self.client_id,
                doc_id: self.doc_id.clone(),
            })
            .expect("Thread error");
    }
}

fn main() {
    println!("Starting...");
    let (tx, rx) = channel();

    spawn(move || {
        let mut settings = Settings::default();
        settings.max_connections = 100_000;

        Builder::new()
            .with_settings(settings)
            .build(move |out: ws::Sender| Server::new(out, tx.clone()))
            .expect("WS builder failed")
            .listen("0.0.0.0:4000")
            .expect("Listener on port 4000 failed")
    });

    let mut docs: HashMap<String, Doc> = HashMap::new();

    loop {
        let _ = clearscreen::clear();
        println!(
            "relay.snlx.net\n\nSTATE: {}\nDOCS:  {}\nCONNS: {}",
            "ONLINE".green(),
            docs.len().to_string().blue(),
            docs.iter()
                .map(|(_id, doc)| doc.clients.len())
                .sum::<usize>()
        );

        let event = rx.recv().unwrap();

        match event {
            Event::Connect {
                client,
                client_id,
                doc_id,
            } => match docs.get_mut(&doc_id) {
                Some(doc) => {
                    let _ = client.send(doc.body.clone());
                    doc.clients.insert(client_id, client);
                }
                None => {
                    let _ = client.send(String::new());
                    docs.insert(
                        doc_id,
                        Doc {
                            clients: HashMap::from([(client_id, client)]),
                            body: String::new(),
                        },
                    );
                }
            },
            Event::Disconnect { client_id, doc_id } => {
                let Some(doc) = docs.get_mut(&doc_id) else {
                    return;
                };

                doc.clients.remove(&client_id);

                if doc.clients.is_empty() {
                    docs.remove(&doc_id);
                }
            }
            Event::Message {
                client_id,
                doc_id,
                body,
            } => {
                let Some(doc) = docs.get_mut(&doc_id) else {
                    return;
                };

                doc.body = body.clone();

                doc.clients
                    .iter()
                    .filter(|&(id, _sender)| *id != client_id)
                    .for_each(|(_id, sender)| {
                        let _ = sender.send(body.clone());
                    });
            }
        }
    }
}
