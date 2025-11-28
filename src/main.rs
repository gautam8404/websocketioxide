use axum::routing::get;
// use rmpv::Value;
use socketioxide::{
    extract::{AckSender, Data, SocketRef},
    SocketIo,
};
use serde_json::Value;
use serde::{Serialize, Deserialize};
// use tracing::{info, warn, error};
use log::{info};
use tracing_subscriber::FmtSubscriber;
// async fn on_connect(socket: SocketRef, Data(data): Data<Value>) {
//     info!(ns = socket.ns(), ?socket.id, "Socket.IO connected");
//     socket.emit("auth", &data).ok();
//
//     socket.on("message", async |socket: SocketRef, Data::<Value>(data)| {
//         info!(?data, "Received event:");
//         socket.emit("message-back", &data).ok();
//     });
//
//     socket.on(
//         "message-with-ack",
//         async |Data::<Value>(data), ack: AckSender| {
//             info!(?data, "Received event");
//             ack.send(&data).ok();
//         },
//     );
// }


#[derive(Serialize, Deserialize, Debug, Clone, Copy)]
struct InputReq {
    start_val: u32,
    end_val: u32,
    increment_val: u32
}


async fn on_stream_data(socket: SocketRef, Data(data): Data<InputReq>) {
    info!("Received data: {:?}", data);


    let mut stream: Vec<u32> = Vec::new();

    for i in (data.start_val..data.end_val).step_by(data.increment_val as usize) {
        stream.push(i);
    }


    socket.emit("stream-data-back",  &stream).expect("failed to send data");
}

// async fn on_connect(socket: SocketRef) {
//     info!(ns = socket.ns(), ?socket.id, "Socket.IO connected");
// }

async fn on_connect(socket: SocketRef, Data(data): Data<Value>) {
    // info!("{} {} {}", ns = socket.ns(), socket.id, "Socket.IO connected");
    // socket.emit("auth", &data).ok();

    socket.on("message", async |socket: SocketRef, Data::<Value>(data)| {
        info!("Received data message: {:?}", data);
        // socket.emit("message-back", &data).ok();
        // serde::Deserialize()
    });

    socket.on(
        "message-with-ack",
        async |Data::<Value>(data), ack: AckSender| {
            // info!(?data, "Received event");
            info!("Received ack: {:?}", data);
            ack.send(&data).ok();
        },
    );

    socket.on(
        "stream-data",
        on_stream_data
    );


}


#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    pretty_env_logger::init();
    let (layer, io) = SocketIo::new_layer();

    // Register a handler for the default namespace
    // io.ns("/", async |s: SocketRef| {
    //     // For each "message" event received, send a "message-back" event with the "Hello World!" event
    //     s.on("message", async |s: SocketRef| {
    //         s.emit("message-back", "Hello World!").ok();
    //     });
    //
    //     s.on("stream-data", on_stream_data)
    // });

    io.ns("/", on_connect);

    let app = axum::Router::new()
    .route("/", get(async || "Hello, World!"))
    .layer(layer);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8000").await.unwrap();
    info!("server running on http://0.0.0.0:8000");
    axum::serve(listener, app).await.unwrap();

    Ok(())
}