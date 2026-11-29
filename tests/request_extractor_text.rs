#![cfg(feature = "text")]

//! Tests for the bytes and text request-body extractors.

use axum::body::Body;
use axum::extract::{FromRequest, Request};
use axum_streams::*;
use bytes::Bytes;
use futures::StreamExt;

fn request(content_type: &str, chunks: Vec<Vec<u8>>) -> Request {
    let stream = futures::stream::iter(chunks.into_iter().map(Ok::<_, std::io::Error>));
    Request::builder()
        .method("POST")
        .uri("/ingest")
        .header("content-type", content_type)
        .body(Body::from_stream(stream))
        .unwrap()
}

fn with_config<FMT: Clone + Send + Sync + 'static>(mut req: Request, format: FMT) -> Request {
    req.extensions_mut()
        .insert(StreamBodyFromConfig::new(format));
    req
}

fn with_options(mut req: Request, options: StreamBodyFromOptions) -> Request {
    req.extensions_mut().insert(options);
    req
}

async fn collect<FMT, T>(extracted: StreamBodyFrom<FMT, T>) -> Vec<T> {
    extracted
        .map(|item| item.expect("no item may fail"))
        .collect()
        .await
}

#[tokio::test]
async fn delimited_bytes_are_split_across_chunk_boundaries() {
    let body = b"one\0two\0three\0";

    for size in 1..=body.len() {
        let chunks = body.chunks(size).map(<[u8]>::to_vec).collect();
        let req = with_config(
            request("application/octet-stream", chunks),
            BytesStreamFormat::new().with_delimiter([0u8]),
        );
        let extracted = <BytesStreamFrom as FromRequest<()>>::from_request(req, &())
            .await
            .expect("extraction must succeed");

        assert_eq!(
            collect(extracted).await,
            vec![
                Bytes::from_static(b"one"),
                Bytes::from_static(b"two"),
                Bytes::from_static(b"three")
            ],
            "failed at chunk size {size}"
        );
    }
}

/// With no delimiter there is nothing to split on, so frames are cut at `max_obj_len`.
#[tokio::test]
async fn undelimited_bytes_arrive_in_max_obj_len_frames() {
    let req = with_options(
        request("application/x-anything", vec![b"abcdefgh".to_vec()]),
        StreamBodyFromOptions::new().max_obj_len(3),
    );
    let extracted = <BytesStreamFrom as FromRequest<()>>::from_request(req, &())
        .await
        .expect("any content type is accepted");

    assert_eq!(
        collect(extracted).await,
        vec![
            Bytes::from_static(b"abc"),
            Bytes::from_static(b"def"),
            Bytes::from_static(b"gh")
        ]
    );
}

#[tokio::test]
async fn delimited_text_is_split_into_strings() {
    let req = with_config(
        request("text/plain; charset=utf-8", vec![b"alpha\nbeta\n".to_vec()]),
        TextStreamFormat::new().with_delimiter("\n"),
    );
    let extracted = <TextStreamFrom as FromRequest<()>>::from_request(req, &())
        .await
        .expect("extraction must succeed");

    assert_eq!(
        collect(extracted).await,
        vec!["alpha".to_string(), "beta".to_string()]
    );
}

#[tokio::test]
async fn undelimited_text_arrives_in_max_obj_len_frames() {
    let req = with_options(
        request("text/plain", vec![b"abcdefg".to_vec()]),
        StreamBodyFromOptions::new().max_obj_len(4),
    );
    let extracted = <TextStreamFrom as FromRequest<()>>::from_request(req, &())
        .await
        .expect("extraction must succeed");

    assert_eq!(
        collect(extracted).await,
        vec!["abcd".to_string(), "efg".to_string()]
    );
}
