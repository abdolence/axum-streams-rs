use axum::extract::DefaultBodyLimit;
use axum::response::IntoResponse;
use axum::routing::*;
use axum::{Extension, Router};

use futures::prelude::*;
use serde::{Deserialize, Serialize};
use struct_path::path_segments;
use tokio::net::TcpListener;

use axum_streams::*;

#[derive(Debug, Clone, Deserialize, Serialize)]
struct MyItem {
    some_test_field: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct MyEnvelopeStructure {
    other_field: String,
    result: MyResultStructure,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct MyResultStructure {
    page: MyPageStructure,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
struct MyPageStructure {
    number: u32,
    items: Vec<MyItem>,
}

/// What an upload carries around its items. It has no `items` field: the extractor takes the
/// array out of the envelope and streams it separately.
#[derive(Debug, Deserialize)]
struct UploadedEnvelope {
    other_field: String,
    result: UploadedResult,
}

#[derive(Debug, Deserialize)]
struct UploadedResult {
    page: UploadedPage,
}

#[derive(Debug, Deserialize)]
struct UploadedPage {
    number: u32,
}

/// Checked against `MyEnvelopeStructure` at compile time, so renaming a field there breaks this
/// line instead of the route at runtime.
fn items_path() -> [&'static str; 3] {
    path_segments!(MyEnvelopeStructure::result.page.items)
}

fn source_test_stream() -> impl Stream<Item = MyItem> {
    // Simulating a stream with a plain vector and throttling to show how it works
    tokio_stream::StreamExt::throttle(
        stream::iter(vec![
            MyItem {
                some_test_field: "test1".to_string()
            };
            100
        ]),
        std::time::Duration::from_millis(50),
    )
}

async fn test_json_array_stream() -> impl IntoResponse {
    let envelope = MyEnvelopeStructure {
        other_field: "test".to_string(),
        result: MyResultStructure {
            page: MyPageStructure {
                number: 1,
                items: Vec::new(),
            },
        },
    };
    // The array replaces `result.page.items` in the envelope
    StreamBodyAs::json_array_with_envelope(source_test_stream(), envelope, items_path())
}

async fn test_json_array_upload(
    JsonArrayWithEnvelopeFrom {
        mut items,
        envelope,
    }: JsonArrayWithEnvelopeFrom<UploadedEnvelope, MyItem>,
) -> Result<String, StreamBodyFromError> {
    // Each item is handled and dropped as it arrives, so memory use does not grow with the size
    // of the upload.
    let mut count = 0;
    while let Some(_item) = items.try_next().await? {
        count += 1;
    }

    // The envelope is complete only once the items have been read to the end.
    let envelope = envelope.await?;

    Ok(format!(
        "{count} items on page {}, other_field: {}\n",
        envelope.result.page.number, envelope.other_field
    ))
}

#[tokio::main]
async fn main() {
    // The upload route carries its own path and lifts the default body limit, which would
    // otherwise cap a streamed upload at 2 MiB.
    let upload = Router::new()
        .route("/json-array-upload", post(test_json_array_upload))
        .layer(Extension(StreamBodyFromConfig::new(JsonPath::from(
            items_path(),
        ))))
        .layer(DefaultBodyLimit::disable());

    let app = Router::new()
        // Streams the items inside the envelope:
        //   curl localhost:8080/json-array-stream
        .route("/json-array-stream", get(test_json_array_stream))
        // Reads the same shape back, the items and the envelope around them:
        //   curl -X POST localhost:8080/json-array-upload -H 'content-type: application/json' \
        //     -d '{"other_field":"test","result":{"page":{"number":1,"items":[{"some_test_field":"a"},{"some_test_field":"b"}]}}}'
        // prints: 2 items on page 1, other_field: test
        .merge(upload);

    let listener = TcpListener::bind("127.0.0.1:8080").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
