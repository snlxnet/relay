fn main() {
    println!("Starting...");

    parity_ws::listen("0.0.0.0:4000", |out| {
        let _ = out.send("Hello!");

        move |msg| {
            println!("Got message {}\nFrom {:#?}", msg, &out);
            out.send("ok")
        }
    })
    .expect("Listener on port 4000 failed")
}
