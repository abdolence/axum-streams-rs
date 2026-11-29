#![allow(unused_parens, clippy::new_without_default, clippy::needless_lifetimes)]
#![forbid(unsafe_code)]

//! # axum HTTP streaming body support for different formats:
//! - JSON array stream format
//! - JSON Lines (NL/NewLines) format
//! - CSV stream format
//! - Protobuf len-prefixed stream format
//! - Arrow IPC stream format
//! - Bytes stream format
//! - Text stream format
//!
//! [JSON Streaming](https://en.wikipedia.org/wiki/JSON_streaming) is a term referring to streaming a
//! stream of element as independent JSON objects as a continuous HTTP request or response.
//!
//! This type of responses are useful when you are reading huge stream of objects from some source (such as database, file, etc)
//! and want to avoid huge memory allocations to store on the server side.
//!
//! # Receiving a streamed request body
//!
//! The same formats work the other way round. [`StreamBodyFrom`] and its per-format aliases
//! ([`JsonNlStreamFrom`], [`JsonArrayStreamFrom`], [`CsvStreamFrom`], [`ProtobufStreamFrom`],
//! [`ArrowIpcStreamFrom`], [`BytesStreamFrom`], [`TextStreamFrom`]) are extractors that decode an upload into a stream of items, so a
//! handler processes a body of any size a record at a time.
//!
//! A route taking one needs `.layer(DefaultBodyLimit::disable())`: a streaming upload is
//! exactly what axum's default body limit exists to stop. The extractor honours that limit
//! rather than escaping it, so a body over it reports as `413` rather than being read anyway.
//! Note the limit applies at 2 MiB even when no limit was configured explicitly, so a route
//! that does not disable it caps uploads there.
//!
//! # Example
//!
//! ```rust
//! # #[cfg(all(feature = "json", feature = "csv"))]
//! # mod example {
//! use axum::{
//!     Router,
//!     routing::get,
//!     http::{StatusCode, header::CONTENT_TYPE},
//!     response::{Response, IntoResponse},
//! };
//! use futures::Stream;
//! use axum_streams::*;
//! use serde::Serialize;
//!
//! #[derive(Debug, Clone, Serialize)]
//! struct MyTestStructure {
//!     some_test_field: String
//! }
//!
//! // Your possibly stream of objects
//! fn my_source_stream() -> impl Stream<Item=MyTestStructure> {
//!     // Simulating a stream with a plain vector and throttling to show how it works
//!     use tokio_stream::StreamExt;
//!     futures::stream::iter(vec![
//!         MyTestStructure {
//!             some_test_field: "test1".to_string()
//!         }; 1000
//!     ]).throttle(std::time::Duration::from_millis(50))
//! }
//!
//! // Route implementation:
//! async fn test_json_array_stream() -> impl IntoResponse {
//!     StreamBodyAs::json_array(my_source_stream())
//! }
//! async fn test_json_nl_stream() -> impl IntoResponse {
//!     StreamBodyAs::json_nl(my_source_stream())
//! }
//!
//! async fn test_csv_stream() -> impl IntoResponse {
//!     StreamBodyAs::csv(my_source_stream())
//!     // Which is the same as:
//!     // StreamBodyWith::new(CsvStreamFormat::new(
//!     //    true, // with_header
//!     //    b',' // CSV delimiter
//!     //), my_source_stream())
//! }
//!
//! # }
//! # fn main() {}
//! ```
//!
//! # Bytes and text
//!
//! The `bytes` and `text` features stream raw bytes and UTF-8 text, written one after another
//! unless the format sets a delimiter. [`BytesStreamFormat`] documents how items are delimited
//! and decoded, and [`TextStreamFormat`] is its UTF-8 counterpart.
//!
//! `StreamBodyAs::text` writes undelimited text. A delimited text response goes through
//! [`StreamBodyAs::new`] with a configured [`TextStreamFormat`]:
//!
//! ```rust
//! # #[cfg(feature = "text")]
//! # fn example() {
//! use axum_streams::*;
//! use futures::StreamExt;
//!
//! let lines = futures::stream::iter(["first".to_string(), "second".to_string()]);
//! let body = StreamBodyAs::new(
//!     TextStreamFormat::new().with_delimiter("\n"),
//!     lines.map(Ok::<_, axum::Error>),
//! );
//! # }
//! ```
//!
//! # JSON array inside an object
//!
//! `StreamBodyAs::json_array_with_envelope` writes the array in place of the envelope's value at
//! a path of object keys: `"items"` for a single key, `["result", "page", "items"]` for a nested
//! one. [`JsonArrayStreamFormat::with_envelope`] documents where the array lands when the
//! envelope has no value at the path.
//!
//! The path parameter of `json_array_with_envelope*` no longer accepts a `&String`: pass a
//! `&str` or a `String`.
//!
//! The request side is [`JsonArrayWithEnvelopeFrom`]: it streams the items of the array at a
//! path and resolves the envelope around them as your own type once the items have ended.
//!
//! # Observing stream errors
//!
//! An error occurring mid-stream cannot become an HTTP status code, since the status and
//! headers are already sent; the response is terminated abnormally instead. Use
//! [`StreamBodyAsOptions::on_error`] to observe those errors, or enable the `tracing`
//! feature to have them logged at the `ERROR` level on the `axum_streams` target.
//!
//! # Observing stream progress
//!
//! The body is polled after your handler has returned, so nothing in the handler can report
//! how much of the response actually went out. Enable the `tracing` feature and every body
//! reports its totals once it ends, at `INFO`, on an `http_streams_core::stream` span. Its
//! `items`, `bytes`, `elapsed_ms` and `outcome` are recorded as span fields, so collectors
//! read them as structured values. At `DEBUG` a long-running body additionally reports
//! progress about once a second.
//!
//! The target is `http_streams_core`, shared with the client-side crate. Name both in your
//! filter, so that anything this crate logs itself stays visible:
//! `RUST_LOG=axum_streams=debug,http_streams_core=debug`.
//!
//! The `outcome` separates a `completed` response from an `aborted` one, meaning the client
//! hung up mid-stream. A `failed` body reports at `ERROR` instead.
//!
//! [`StreamBodyAsOptions::on_progress`] exposes the same accounting as a callback for metrics,
//! and [`StreamBodyAsOptions::progress_interval`] / [`StreamBodyAsOptions::progress_items`]
//! control how often it is reported. Nothing is counted unless one of the two is listening.
//!
//! `items` counts the objects successfully read from your source stream, and an item is
//! whatever the format consumes: for the Arrow format that is a `RecordBatch`, not a row.
//!
//! ## Need client support?
//! There is the same functionality for:
//! - [reqwest-streams](https://github.com/abdolence/reqwest-streams-rs).
//!

// Only the format modules drive the encoding pipeline, so with no format enabled there is
// nothing to compile it for. Without this gate a dependency on the crate's default features
// warns about three unused functions.
#[cfg(any(
    feature = "json",
    feature = "csv",
    feature = "protobuf",
    feature = "arrow",
    feature = "bytes",
    feature = "text"
))]
mod stream_encoding;
mod stream_format;
pub use stream_format::*;

mod stream_body_as;
pub use self::stream_body_as::HttpHeaderValue;
pub use self::stream_body_as::StreamBodyAs;
pub use self::stream_body_as::StreamBodyAsErrorHandler;
pub use self::stream_body_as::StreamBodyAsOptions;

mod stream_body_from;
pub use stream_body_from::{
    StreamBodyFrom, StreamBodyFromConfig, StreamBodyFromError, StreamBodyFromOptions,
    StreamBodyFromRejection, DEFAULT_MAX_OBJ_LEN,
};

mod progress;
pub use progress::{StreamBodyAsProgressHandler, StreamBodyOutcome, StreamProgress};

#[cfg(feature = "json")]
mod json_formats;
#[cfg(feature = "json")]
pub use json_formats::{
    EmptyJsonPathError, JsonArrayStreamFormat, JsonArrayStreamFrom, JsonArrayWithEnvelopeFrom,
    JsonPath,
};
#[cfg(feature = "json")]
pub use json_formats::{JsonNewLineStreamFormat, JsonNlStreamFrom};

#[cfg(feature = "csv")]
mod csv_format;
#[cfg(feature = "csv")]
pub use csv_format::{CsvStreamFormat, CsvStreamFrom};
#[cfg(feature = "csv")]
// Re-exported through core so that only one `csv` version is ever in play.
pub use http_streams_core::{QuoteStyle, Terminator};

#[cfg(feature = "bytes")]
mod bytes_format;
#[cfg(feature = "bytes")]
pub use bytes_format::{BytesStreamFormat, BytesStreamFrom};

#[cfg(feature = "text")]
mod text_format;
#[cfg(feature = "text")]
pub use text_format::{TextStreamFormat, TextStreamFrom};

#[cfg(feature = "protobuf")]
mod protobuf_format;
#[cfg(feature = "protobuf")]
pub use protobuf_format::{ProtobufStreamFormat, ProtobufStreamFrom};

#[cfg(feature = "arrow")]
mod arrow_format;
#[cfg(feature = "arrow")]
pub use arrow_format::{ArrowIpcStreamFrom, ArrowRecordBatchIpcStreamFormat};

#[cfg(all(
    test,
    any(
        feature = "json",
        feature = "csv",
        feature = "protobuf",
        feature = "arrow",
        feature = "bytes",
        feature = "text"
    )
))]
mod test_client;
