use crate::stream_body_as::StreamBodyAsOptions;
use crate::stream_encoding::{content_type_headers, encode_items};
use crate::stream_format::StreamingFormat;
use crate::StreamBodyAs;
use futures::stream::BoxStream;
use futures::Stream;
use futures::StreamExt;
use http::HeaderMap;
use http_streams_core::StreamFormat;

pub use http_streams_core::TextStreamFormat;

impl StreamingFormat<String> for TextStreamFormat {
    fn to_bytes_stream<'a, 'b>(
        &'a self,
        stream: BoxStream<'b, Result<String, axum::Error>>,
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
impl<'a> StreamBodyAs<'a> {
    pub fn text<S>(stream: S) -> Self
    where
        S: Stream<Item = String> + 'a + Send,
    {
        Self::new(
            TextStreamFormat::new(),
            stream.map(Ok::<String, axum::Error>),
        )
    }

    pub fn text_with_errors<S, E>(stream: S) -> Self
    where
        S: Stream<Item = Result<String, E>> + 'a + Send,
        E: Into<axum::Error>,
    {
        Self::new(TextStreamFormat::new(), stream)
    }
}

impl StreamBodyAsOptions {
    pub fn text<'a, S>(self, stream: S) -> StreamBodyAs<'a>
    where
        S: Stream<Item = String> + 'a + Send,
    {
        StreamBodyAs::with_options(
            TextStreamFormat::new(),
            stream.map(Ok::<String, axum::Error>),
            self,
        )
    }

    pub fn text_with_errors<'a, S, E>(self, stream: S) -> StreamBodyAs<'a>
    where
        S: Stream<Item = Result<String, E>> + 'a + Send,
        E: Into<axum::Error>,
    {
        StreamBodyAs::with_options(TextStreamFormat::new(), stream, self)
    }
}

/// A request body of UTF-8 text, decoded into a stream of `String`.
///
/// Only `text/plain` is accepted. A frame that is not valid UTF-8 is reported as an error item and
/// the stream carries on with the next frame. How the body is split into items is set by
/// [`TextStreamFormat`]; to split on a delimiter, attach the format to the route:
///
/// ```rust,no_run
/// use axum::extract::DefaultBodyLimit;
/// use axum::{routing::post, Extension, Router};
/// use axum_streams::{StreamBodyFromConfig, TextStreamFormat, TextStreamFrom};
/// use futures::StreamExt;
///
/// async fn ingest(mut lines: TextStreamFrom) -> String {
///     let mut count = 0;
///     while let Some(line) = lines.next().await {
///         if line.is_ok() {
///             count += 1;
///         }
///     }
///     format!("{count}")
/// }
///
/// let app: Router = Router::new()
///     .route("/ingest", post(ingest))
///     .layer(Extension(StreamBodyFromConfig::new(
///         TextStreamFormat::new().with_delimiter("\n"),
///     )))
///     .layer(DefaultBodyLimit::disable());
/// ```
pub type TextStreamFrom = crate::StreamBodyFrom<TextStreamFormat, String>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_client::*;
    use crate::StreamBodyAs;
    use axum::{routing::*, Router};
    use futures::stream;

    #[tokio::test]
    async fn serialize_text_stream_format() {
        let test_stream_vec = vec![
            String::from("bar1"),
            String::from("bar2"),
            String::from("bar3"),
            String::from("bar4"),
            String::from("bar5"),
            String::from("bar6"),
            String::from("bar7"),
            String::from("bar8"),
            String::from("bar9"),
        ];

        let test_stream = Box::pin(stream::iter(test_stream_vec.clone()));

        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::new(
                    TextStreamFormat::new(),
                    test_stream.map(Ok::<_, axum::Error>),
                )
            }),
        );

        let client = TestClient::new(app).await;

        let expected_text_buf: Vec<u8> = test_stream_vec
            .iter()
            .flat_map(|obj| {
                let obj_vec = obj.as_bytes().to_vec();
                obj_vec
            })
            .collect();

        let res = client.get("/").send().await.unwrap();
        let body = res.bytes().await.unwrap().to_vec();

        assert_eq!(body, expected_text_buf);
    }

    #[tokio::test]
    async fn serialize_delimited_text_stream_format() {
        let test_stream =
            stream::iter(vec!["alpha", "beta", "gamma"].into_iter().map(String::from));

        let app = Router::new().route(
            "/",
            get(|| async {
                StreamBodyAs::new(
                    TextStreamFormat::new().with_delimiter("\n"),
                    test_stream.map(Ok::<_, axum::Error>),
                )
            }),
        );

        let client = TestClient::new(app).await;

        let res = client.get("/").send().await.unwrap();
        assert_eq!(
            res.headers()
                .get("content-type")
                .and_then(|h| h.to_str().ok()),
            Some("text/plain; charset=utf-8")
        );
        assert_eq!(res.bytes().await.unwrap().as_ref(), b"alpha\nbeta\ngamma\n");
    }
}
