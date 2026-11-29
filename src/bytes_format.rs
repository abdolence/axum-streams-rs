//! Raw bytes, optionally delimited.
//!
//! The format itself lives in [`http_streams_core`] and is re-exported here unchanged, so that
//! this crate and `reqwest-streams` produce byte-identical bodies from one implementation.
//! What remains here is the [`StreamingFormat`] shim and the response headers.

use crate::stream_body_as::StreamBodyAsOptions;
use crate::stream_encoding::encode_items;
use crate::stream_format::StreamingFormat;
use crate::StreamBodyAs;
use bytes::Bytes;
use futures::stream::BoxStream;
use futures::Stream;
use futures::StreamExt;
use http::HeaderMap;

pub use http_streams_core::BytesStreamFormat;

/// Encodes anything that is a byte slice: `Bytes`, `Vec<u8>`, `&'static [u8]`, `String`.
impl<T> StreamingFormat<T> for BytesStreamFormat
where
    T: AsRef<[u8]> + Send + 'static,
{
    fn to_bytes_stream<'a, 'b>(
        &'a self,
        stream: BoxStream<'b, Result<T, axum::Error>>,
        _: &'a StreamBodyAsOptions,
    ) -> BoxStream<'b, Result<axum::body::Bytes, axum::Error>> {
        encode_items(self, stream)
    }

    fn http_response_headers(&self, options: &StreamBodyAsOptions) -> Option<HeaderMap> {
        let mut header_map = HeaderMap::new();
        header_map.insert(
            http::header::CONTENT_TYPE,
            options.content_type.clone().unwrap_or_else(|| {
                http::header::HeaderValue::from_static("application/octet-stream")
            }),
        );
        Some(header_map)
    }

    fn format_name(&self) -> Option<&str> {
        Some("bytes")
    }
}

impl<'a> StreamBodyAs<'a> {
    pub fn bytes<S, T>(format: BytesStreamFormat, stream: S) -> Self
    where
        S: Stream<Item = T> + 'a + Send,
        T: AsRef<[u8]> + Send + 'static,
    {
        Self::new(format, stream.map(Ok::<T, axum::Error>))
    }

    pub fn bytes_with_errors<S, T, E>(format: BytesStreamFormat, stream: S) -> Self
    where
        S: Stream<Item = Result<T, E>> + 'a + Send,
        T: AsRef<[u8]> + Send + 'static,
        E: Into<axum::Error>,
    {
        Self::new(format, stream)
    }
}

impl StreamBodyAsOptions {
    pub fn bytes<'a, S, T>(self, format: BytesStreamFormat, stream: S) -> StreamBodyAs<'a>
    where
        S: Stream<Item = T> + 'a + Send,
        T: AsRef<[u8]> + Send + 'static,
    {
        StreamBodyAs::with_options(format, stream.map(Ok::<T, axum::Error>), self)
    }

    pub fn bytes_with_errors<'a, S, T, E>(
        self,
        format: BytesStreamFormat,
        stream: S,
    ) -> StreamBodyAs<'a>
    where
        S: Stream<Item = Result<T, E>> + 'a + Send,
        T: AsRef<[u8]> + Send + 'static,
        E: Into<axum::Error>,
    {
        StreamBodyAs::with_options(format, stream, self)
    }
}

/// A request body of raw bytes, decoded into a stream of [`Bytes`].
///
/// Any `Content-Type` is accepted, though a request with none is still rejected unless
/// [`StreamBodyFromOptions::validate_content_type`](crate::StreamBodyFromOptions::validate_content_type)
/// is turned off.
///
/// With no delimiter there is nothing to split on, so the body arrives in frames of
/// `max_obj_len` bytes ([`DEFAULT_MAX_OBJ_LEN`](crate::DEFAULT_MAX_OBJ_LEN) unless configured),
/// the last one holding whatever is left. To split on a delimiter, attach the format to the route:
///
/// ```rust,no_run
/// use axum::extract::DefaultBodyLimit;
/// use axum::{routing::post, Extension, Router};
/// use axum_streams::{BytesStreamFormat, BytesStreamFrom, StreamBodyFromConfig};
/// use futures::StreamExt;
///
/// async fn ingest(mut records: BytesStreamFrom) -> String {
///     let mut count = 0;
///     while let Some(record) = records.next().await {
///         if record.is_ok() {
///             count += 1;
///         }
///     }
///     format!("{count}")
/// }
///
/// let app: Router = Router::new()
///     .route("/ingest", post(ingest))
///     .layer(Extension(StreamBodyFromConfig::new(
///         BytesStreamFormat::new().with_delimiter("\n"),
///     )))
///     .layer(DefaultBodyLimit::disable());
/// ```
pub type BytesStreamFrom = crate::StreamBodyFrom<BytesStreamFormat, Bytes>;

#[cfg(test)]
mod tests {
    use crate::test_client::*;
    use crate::*;
    use axum::{routing::*, Router};
    use bytes::Bytes;
    use futures::stream;

    #[tokio::test]
    async fn serialize_delimited_bytes_stream_format() {
        let items = vec![
            Bytes::from_static(&[0x00, 0xff]),
            Bytes::from_static(&[0xc3, 0x28]),
            Bytes::new(),
        ];

        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::bytes(
                    BytesStreamFormat::new().with_delimiter([0x0a]),
                    stream::iter(items),
                )
            }),
        );

        let client = TestClient::new(app).await;

        let res = client.get("/").send().await.unwrap();
        assert_eq!(
            res.headers()
                .get("content-type")
                .and_then(|h| h.to_str().ok()),
            Some("application/octet-stream")
        );
        assert_eq!(
            res.bytes().await.unwrap().as_ref(),
            [0x00, 0xff, 0x0a, 0xc3, 0x28, 0x0a, 0x0a]
        );
    }

    #[tokio::test]
    async fn serialize_bytes_stream_with_options() {
        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAsOptions::new()
                    .content_type(HttpHeaderValue::from_static("image/png"))
                    .bytes_with_errors(
                        BytesStreamFormat::new().with_separator(b", "),
                        stream::iter(vec![
                            Ok::<_, axum::Error>(b"ab".to_vec()),
                            Ok(b"cd".to_vec()),
                        ]),
                    )
            }),
        );

        let client = TestClient::new(app).await;

        let res = client.get("/").send().await.unwrap();
        assert_eq!(
            res.headers()
                .get("content-type")
                .and_then(|h| h.to_str().ok()),
            Some("image/png")
        );
        assert_eq!(res.bytes().await.unwrap().as_ref(), b"ab, cd");
    }
}
