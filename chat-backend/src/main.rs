use axum::{
    extract::ws::{Message, WebSocket},
    extract::WebSocketUpgrade,
    response::IntoResponse,
    routing::get,
    Router,
};
use futures::{SinkExt, StreamExt};
use std::sync::Arc;
use tokio::sync::broadcast;

#[tokio::main]
async fn main() {
    
    let (tx, _rx) = broadcast::channel::<String>(100);
    let tx = Arc::new(tx);

    let app = Router::new()
        .route("/", get(root))
        .route("/ws", get({
            let tx = tx.clone();
            move |ws| ws_handler(ws, tx.clone())
        }));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server running at http://127.0.0.1:3000");
    axum::serve(listener, app).await.unwrap();
}

async fn root() -> &'static str {
    "Hello, World!"
}

async fn ws_handler(ws: WebSocketUpgrade, tx: Arc<broadcast::Sender<String>>) -> impl IntoResponse {
    ws.on_upgrade(move |socket| handle_socket(socket, tx))
}

async fn handle_socket(socket: WebSocket, tx: Arc<broadcast::Sender<String>>) {
    println!("New WebSocket connection!");

    // Split the socket into sender and receiver parts
    let (mut sender, mut receiver) = socket.split();
    
    // Each client gets its own receiver
    let mut rx = tx.subscribe();

    // Task: forward messages from broadcast channel to this socket
    let mut send_task = tokio::spawn(async move {
        while let Ok(msg) = rx.recv().await {
            if sender.send(Message::Text(msg.into())).await.is_err() {
                break;
            }
        }
    });

    // Task: read messages from this client and broadcast them
    let mut recv_task = tokio::spawn({
        let tx = tx.clone();
        async move {
            while let Some(Ok(Message::Text(text))) = receiver.next().await {
                let text_str = text.to_string();
                println!("Received: {}", text_str);
                let _ = tx.send(text_str); // broadcast to all
            }
        }
    });

    // Wait until either task finishes
    tokio::select! {
        _ = (&mut send_task) => recv_task.abort(),
        _ = (&mut recv_task) => send_task.abort(),
    }
}