use axum::response::IntoResponse;
use axum::routing::*;
use axum::Router;

use bytes::Bytes;
use futures::{stream, Stream};
use tokio::net::TcpListener;
use tokio_stream::StreamExt;

use axum_streams::*;

fn source_bytes_stream() -> impl Stream<Item = Bytes> {
    // Simulating a stream with a plain vector and throttling to show how it works
    stream::iter((0u8..100).map(|n| Bytes::from(vec![n, n, n])))
        .throttle(std::time::Duration::from_millis(50))
}

fn source_text_stream() -> impl Stream<Item = String> {
    stream::iter((0..100).map(|n| format!("line {n}")))
        .throttle(std::time::Duration::from_millis(50))
}

async fn test_bytes_stream() -> impl IntoResponse {
    // Nothing separates the items by default; here each one is followed by a zero byte
    StreamBodyAs::bytes(
        BytesStreamFormat::new().with_delimiter([0u8]),
        source_bytes_stream(),
    )
}

async fn test_delimited_text_stream() -> impl IntoResponse {
    StreamBodyAs::new(
        TextStreamFormat::new().with_delimiter("\n"),
        source_text_stream().map(Ok::<_, axum::Error>),
    )
}

#[tokio::main]
async fn main() {
    // build our application with a route
    let app = Router::new()
        .route("/bytes-stream", get(test_bytes_stream))
        .route("/text-stream", get(test_delimited_text_stream));

    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
