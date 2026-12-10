use parity_ws as ws;
use ws::{Handler, Response, Sender};

struct Server {
    out: Sender,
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

    ws::listen("0.0.0.0:4000", |out| Server { out }).expect("Listener on port 4000 failed")
}
