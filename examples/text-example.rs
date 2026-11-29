use axum::response::IntoResponse;
use axum::routing::*;
use axum::Router;

use futures::{stream, Stream};
use tokio::net::TcpListener;
use tokio_stream::StreamExt;

use axum_streams::*;

fn source_test_stream() -> impl Stream<Item = String> {
    // Simulating a stream with a plain vector and throttling to show how it works
    stream::iter(vec![
        "苟利国家生死以，岂因祸福避趋之？".to_string();
        1000
    ])
    .throttle(std::time::Duration::from_millis(50))
}

async fn test_text_stream() -> impl IntoResponse {
    StreamBodyAsOptions::new()
        .content_type(HttpHeaderValue::from_static("text/plain; charset=utf-8"))
        .text(source_test_stream())
}

async fn test_delimited_text_stream() -> impl IntoResponse {
    // `StreamBodyAs::text` writes the lines undelimited; a delimiter needs a configured format
    StreamBodyAs::new(
        TextStreamFormat::new().with_delimiter("\n"),
        source_test_stream().map(Ok::<_, axum::Error>),
    )
}

#[tokio::main]
async fn main() {
    // build our application with a route
    let app = Router::new()
        .route("/text-stream", get(test_text_stream))
        .route("/delimited-text-stream", get(test_delimited_text_stream));

    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
