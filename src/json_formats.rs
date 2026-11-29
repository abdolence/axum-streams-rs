use crate::stream_body_as::StreamBodyAsOptions;
use crate::stream_encoding::{content_type_headers, encode_items};
use crate::stream_format::StreamingFormat;
use crate::StreamBodyAs;
use futures::stream::BoxStream;
use futures::Stream;
use futures::StreamExt;
use http::HeaderMap;
use http_streams_core::StreamFormat;
use serde::Serialize;

pub use http_streams_core::{
    EmptyJsonPathError, JsonArrayStreamFormat, JsonNewLineStreamFormat, JsonPath,
};

impl<T, E> StreamingFormat<T> for JsonArrayStreamFormat<E>
where
    T: Serialize + Send + Sync + 'static,
    E: Serialize + Send + Sync + 'static,
{
    fn to_bytes_stream<'a, 'b>(
        &'a self,
        stream: BoxStream<'b, Result<T, axum::Error>>,
        _: &'a StreamBodyAsOptions,
    ) -> BoxStream<'b, Result<axum::body::Bytes, axum::Error>> {
        encode_items(self, stream)
    }

    fn http_response_headers(&self, options: &StreamBodyAsOptions) -> Option<HeaderMap> {
        content_type_headers(self, options)
    }

    fn format_name(&self) -> Option<&str> {
        Some(StreamFormat::format_name(self))
    }
}

impl<T> StreamingFormat<T> for JsonNewLineStreamFormat
where
    T: Serialize + Send + Sync + 'static,
{
    fn to_bytes_stream<'a, 'b>(
        &'a self,
        stream: BoxStream<'b, Result<T, axum::Error>>,
        _: &'a StreamBodyAsOptions,
    ) -> BoxStream<'b, Result<axum::body::Bytes, axum::Error>> {
        encode_items(self, stream)
    }

    fn http_response_headers(&self, options: &StreamBodyAsOptions) -> Option<HeaderMap> {
        content_type_headers(self, options)
    }

    fn format_name(&self) -> Option<&str> {
        Some(StreamFormat::format_name(self))
    }
}

impl<'a> crate::StreamBodyAs<'a> {
    pub fn json_array<S, T>(stream: S) -> Self
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = T> + 'a + Send,
    {
        Self::new(
            JsonArrayStreamFormat::new(),
            stream.map(Ok::<T, axum::Error>),
        )
    }

    pub fn json_array_with_errors<S, T, E>(stream: S) -> Self
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = Result<T, E>> + 'a + Send,
        E: Into<axum::Error>,
    {
        Self::new(JsonArrayStreamFormat::new(), stream)
    }

    pub fn json_array_with_envelope<S, T, EN>(
        stream: S,
        envelope: EN,
        path: impl Into<JsonPath>,
    ) -> Self
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = T> + 'a + Send,
        EN: Serialize + Send + Sync + 'static,
    {
        Self::new(
            JsonArrayStreamFormat::with_envelope(envelope, path),
            stream.map(Ok::<T, axum::Error>),
        )
    }

    pub fn json_array_with_envelope_errors<S, T, E, EN>(
        stream: S,
        envelope: EN,
        path: impl Into<JsonPath>,
    ) -> Self
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = Result<T, E>> + 'a + Send,
        E: Into<axum::Error>,
        EN: Serialize + Send + Sync + 'static,
    {
        Self::new(JsonArrayStreamFormat::with_envelope(envelope, path), stream)
    }

    pub fn json_nl<S, T>(stream: S) -> Self
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = T> + 'a + Send,
    {
        Self::new(
            JsonNewLineStreamFormat::new(),
            stream.map(Ok::<T, axum::Error>),
        )
    }

    pub fn json_nl_with_errors<S, T, E>(stream: S) -> Self
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = Result<T, E>> + 'a + Send,
        E: Into<axum::Error>,
    {
        Self::new(JsonNewLineStreamFormat::new(), stream)
    }
}

impl StreamBodyAsOptions {
    pub fn json_array<'a, S, T>(self, stream: S) -> StreamBodyAs<'a>
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = T> + 'a + Send,
    {
        StreamBodyAs::with_options(
            JsonArrayStreamFormat::new(),
            stream.map(Ok::<T, axum::Error>),
            self,
        )
    }

    pub fn json_array_with_errors<'a, S, T, E>(self, stream: S) -> StreamBodyAs<'a>
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = Result<T, E>> + 'a + Send,
        E: Into<axum::Error>,
    {
        StreamBodyAs::with_options(JsonArrayStreamFormat::new(), stream, self)
    }

    pub fn json_array_with_envelope<'a, S, T, EN>(
        self,
        stream: S,
        envelope: EN,
        path: impl Into<JsonPath>,
    ) -> StreamBodyAs<'a>
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = T> + 'a + Send,
        EN: Serialize + Send + Sync + 'static,
    {
        StreamBodyAs::with_options(
            JsonArrayStreamFormat::with_envelope(envelope, path),
            stream.map(Ok::<T, axum::Error>),
            self,
        )
    }

    pub fn json_array_with_envelope_errors<'a, S, T, E, EN>(
        self,
        stream: S,
        envelope: EN,
        path: impl Into<JsonPath>,
    ) -> StreamBodyAs<'a>
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = Result<T, E>> + 'a + Send,
        E: Into<axum::Error>,
        EN: Serialize + Send + Sync + 'static,
    {
        StreamBodyAs::with_options(
            JsonArrayStreamFormat::with_envelope(envelope, path),
            stream,
            self,
        )
    }

    pub fn json_nl<'a, S, T>(self, stream: S) -> StreamBodyAs<'a>
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = T> + 'a + Send,
    {
        StreamBodyAs::with_options(
            JsonNewLineStreamFormat::new(),
            stream.map(Ok::<T, axum::Error>),
            self,
        )
    }

    pub fn json_nl_with_errors<'a, S, T, E>(self, stream: S) -> StreamBodyAs<'a>
    where
        T: Serialize + Send + Sync + 'static,
        S: Stream<Item = Result<T, E>> + 'a + Send,
        E: Into<axum::Error>,
    {
        StreamBodyAs::with_options(JsonNewLineStreamFormat::new(), stream, self)
    }
}

/// A request body of JSON Lines, decoded into a stream of `T`.
///
/// ```rust,no_run
/// use axum::extract::DefaultBodyLimit;
/// use axum::{routing::post, Json, Router};
/// use axum_streams::{JsonNlStreamFrom, StreamBodyFromError};
/// use futures::StreamExt;
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct MyItem {
///     field: String,
/// }
///
/// async fn ingest(mut items: JsonNlStreamFrom<MyItem>) -> Result<Json<u64>, StreamBodyFromError> {
///     let mut count = 0;
///     while let Some(item) = items.next().await {
///         // A malformed line is reported here, and the stream carries on to the next.
///         let _item = item?;
///         count += 1;
///     }
///     Ok(Json(count))
/// }
///
/// let app: Router = Router::new()
///     .route("/ingest", post(ingest))
///     .layer(DefaultBodyLimit::disable());
/// ```
pub type JsonNlStreamFrom<T> = crate::StreamBodyFrom<JsonNewLineStreamFormat, T>;

/// A request body of a JSON array, decoded into a stream of `T`.
///
/// Elements are not independently framed, so a JSON syntax error ends the stream. An element
/// that is valid JSON but does not deserialise as `T` is reported as an error item, and the
/// stream carries on with the next element.
///
/// The decoder expects a bare array by default. For an array nested inside other fields, attach
/// a [`JsonArrayStreamFormat::at_path`] format to the route; the fields around the array are
/// checked and skipped. The extractor reads only an `at_path` format: a
/// [`JsonArrayStreamFormat::with_envelope`] one in a `StreamBodyFromConfig` compiles, but is
/// never looked up, so the body is then read as a bare array.
///
/// ```rust,no_run
/// use axum::extract::DefaultBodyLimit;
/// use axum::{routing::post, Extension, Router};
/// use axum_streams::{JsonArrayStreamFormat, JsonArrayStreamFrom, StreamBodyFromConfig};
/// use futures::StreamExt;
/// use serde::Deserialize;
///
/// #[derive(Deserialize)]
/// struct MyItem {
///     field: String,
/// }
///
/// async fn ingest(mut items: JsonArrayStreamFrom<MyItem>) -> String {
///     let mut count = 0;
///     while let Some(item) = items.next().await {
///         if item.is_ok() {
///             count += 1;
///         }
///     }
///     format!("{count}")
/// }
///
/// let app: Router = Router::new()
///     .route("/ingest", post(ingest))
///     .layer(Extension(StreamBodyFromConfig::new(
///         JsonArrayStreamFormat::at_path(["result", "page", "items"]),
///     )))
///     .layer(DefaultBodyLimit::disable());
/// ```
pub type JsonArrayStreamFrom<T> = crate::StreamBodyFrom<JsonArrayStreamFormat<()>, T>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_client::*;
    use crate::{HttpHeaderValue, StreamBodyAs, StreamBodyAsOptions};
    use axum::{routing::*, Router};
    use futures::stream;

    #[tokio::test]
    async fn serialize_json_array_stream_format() {
        #[derive(Debug, Clone, Serialize)]
        struct TestOutputStructure {
            foo: String,
        }

        let test_stream_vec = vec![
            TestOutputStructure {
                foo: "bar".to_string()
            };
            7
        ];

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::new(
                    JsonArrayStreamFormat::new(),
                    test_stream.map(Ok::<_, axum::Error>),
                )
            }),
        );

        let client = TestClient::new(app).await;

        let expected_json = serde_json::to_string(&test_stream_vec).unwrap();
        let res = client.get("/").send().await.unwrap();
        assert_eq!(
            res.headers()
                .get("content-type")
                .and_then(|h| h.to_str().ok()),
            Some("application/json")
        );

        let body = res.text().await.unwrap();

        assert_eq!(body, expected_json);
    }

    #[tokio::test]
    async fn serialize_json_nl_stream_format() {
        #[derive(Debug, Clone, Serialize)]
        struct TestOutputStructure {
            foo: String,
        }

        let test_stream_vec = vec![
            TestOutputStructure {
                foo: "bar".to_string()
            };
            7
        ];

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::new(
                    JsonNewLineStreamFormat::new(),
                    test_stream.map(Ok::<_, axum::Error>),
                )
            }),
        );

        let client = TestClient::new(app).await;

        let expected_json = test_stream_vec
            .iter()
            .map(|item| serde_json::to_string(item).unwrap())
            .collect::<Vec<String>>()
            .join("\n")
            + "\n";

        let res = client.get("/").send().await.unwrap();
        assert_eq!(
            res.headers()
                .get("content-type")
                .and_then(|h| h.to_str().ok()),
            Some("application/jsonstream")
        );

        let body = res.text().await.unwrap();

        assert_eq!(body, expected_json);
    }

    #[tokio::test]
    async fn json_nl_response_honours_the_content_type_option() {
        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAsOptions::new()
                    .content_type(HttpHeaderValue::from_static("application/x-ndjson"))
                    .json_nl(stream::iter(vec![1, 2]))
            }),
        );

        let client = TestClient::new(app).await;

        let res = client.get("/").send().await.unwrap();
        assert_eq!(
            res.headers()
                .get("content-type")
                .and_then(|h| h.to_str().ok()),
            Some("application/x-ndjson")
        );
    }

    #[tokio::test]
    async fn serialize_json_array_stream_with_envelope_format() {
        #[derive(Debug, Clone, Serialize)]
        struct TestItemStructure {
            foo: String,
        }

        #[derive(Debug, Clone, Serialize)]
        struct TestEnvelopeStructure {
            envelope_field: String,
            #[serde(skip_serializing_if = "Vec::is_empty")]
            my_array: Vec<TestItemStructure>,
        }

        let test_stream_vec = vec![
            TestItemStructure {
                foo: "bar".to_string()
            };
            7
        ];

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let test_envelope = TestEnvelopeStructure {
            envelope_field: "test_envelope".to_string(),
            my_array: Vec::new(),
        };

        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::new(
                    JsonArrayStreamFormat::with_envelope(test_envelope, "my_array"),
                    test_stream.map(Ok::<_, axum::Error>),
                )
            }),
        );

        let client = TestClient::new(app).await;

        let expected_envelope = TestEnvelopeStructure {
            envelope_field: "test_envelope".to_string(),
            my_array: test_stream_vec.clone(),
        };

        let expected_json = serde_json::to_string(&expected_envelope).unwrap();
        let res = client.get("/").send().await.unwrap();
        assert_eq!(
            res.headers()
                .get("content-type")
                .and_then(|h| h.to_str().ok()),
            Some("application/json")
        );

        let body = res.text().await.unwrap();

        assert_eq!(body, expected_json);
    }

    #[tokio::test]
    async fn serialize_json_array_stream_with_empty_envelope_format() {
        #[derive(Debug, Clone, Serialize)]
        struct TestItemStructure {
            foo: String,
        }

        #[derive(Debug, Clone, Serialize)]
        struct TestEnvelopeStructure {
            #[serde(skip_serializing_if = "Vec::is_empty")]
            my_array: Vec<TestItemStructure>,
        }

        let test_stream_vec = vec![
            TestItemStructure {
                foo: "bar".to_string()
            };
            7
        ];

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let test_envelope = TestEnvelopeStructure {
            my_array: Vec::new(),
        };

        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::new(
                    JsonArrayStreamFormat::with_envelope(test_envelope, "my_array"),
                    test_stream.map(Ok::<_, axum::Error>),
                )
            }),
        );

        let client = TestClient::new(app).await;

        let expected_envelope = TestEnvelopeStructure {
            my_array: test_stream_vec.clone(),
        };

        let expected_json = serde_json::to_string(&expected_envelope).unwrap();
        let res = client.get("/").send().await.unwrap();
        assert_eq!(
            res.headers()
                .get("content-type")
                .and_then(|h| h.to_str().ok()),
            Some("application/json")
        );

        let body = res.text().await.unwrap();

        assert_eq!(body, expected_json);
    }
}
