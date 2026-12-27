//! What does not need a noglobe server.

use std::pin::Pin;
use std::task::{Context, Poll};

use bytes::Bytes;
use http_body::{Frame, SizeHint};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::task::JoinHandle;

use super::*;
use crate::{Admin, path};

const EXAMPLE_KEY: &str = "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY";
const VECTOR: &str = "https://files.example.com/statements/2026/m%C3%BC%C5%9Ft%C9%99ri%201.pdf?X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIAIOSFODNN7EXAMPLE%2F20260102%2Fus-east-1%2Fs3%2Faws4_request&X-Amz-Date=20260102T030405Z&X-Amz-Expires=2592000&X-Amz-SignedHeaders=host&response-content-disposition=attachment%3B%20filename%3D%22__xar__.pdf%22%3B%20filename%2A%3DUTF-8%27%27%25C3%2587%25C4%25B1xar%25C4%25B1%25C5%259F.pdf&X-Amz-Signature=2a96a70f4aaf81b8a3c3b0c5d7ccce5a92e4a89adb530f809b3f569c6b3af828";

fn example() -> Client {
    Client::new(
        "https://files.example.com",
        "AKIAIOSFODNN7EXAMPLE",
        EXAMPLE_KEY,
    )
    .unwrap()
}

fn days(n: u64) -> Duration {
    Duration::from_secs(n * DAY)
}

fn is_argument<T: fmt::Debug>(result: Result<T, Error>) -> bool {
    matches!(result, Err(Error::Argument(_)))
}

#[test]
fn link_of_the_test_vector() {
    let options = LinkOptions::default().download_as("Çıxarış.pdf");
    let now = from_iso("2026-01-02T03:04:05Z").unwrap();
    let link = example().link_at("statements", "2026/müştəri 1.pdf", days(30), options, now);
    assert_eq!(link.unwrap(), VECTOR);
}

#[test]
fn links_use_the_public_endpoint() {
    let client = example()
        .with_public_endpoint("http://[::1]:8080/")
        .unwrap();
    let link = client
        .create_link("b1b", "k", days(1), LinkOptions::default())
        .unwrap();
    assert!(
        link.starts_with("http://[::1]:8080/b1b/k?X-Amz-Algorithm="),
        "{link}"
    );
    assert!(is_argument(
        example().with_public_endpoint("https://x/path")
    ));
}

#[test]
fn arguments_are_checked() {
    for endpoint in [
        "",
        "files.example.com",
        "ftp://x",
        "https://",
        "https://x/path",
        "https://u:p@x",
        "https://u@x",
        "https://x?q",
        "https://x#f",
    ] {
        assert!(is_argument(Client::new(endpoint, "a", "b")), "{endpoint}");
        assert!(is_argument(Admin::new(endpoint, "a", "b")), "{endpoint}");
    }
    for (access_key, secret_key) in [("", "b"), ("a", ""), ("a\n", "b")] {
        assert!(is_argument(Client::new(
            "https://x",
            access_key,
            secret_key
        )));
    }
    assert!(is_argument(example().with_region("")));
    assert!(is_argument(
        example().with_ca_certificates("not a certificate")
    ));

    let link = |bucket: &str, key: &str, time| {
        example().create_link(bucket, key, time, LinkOptions::default())
    };
    assert!(link("b1b", "k", days(366)).is_ok());
    assert!(is_argument(link("b1b", "k", days(367))));
    assert!(is_argument(link("b1b", "k", Duration::from_millis(999))));
    for key in ["", ".", "a/../b", "a/."] {
        assert!(is_argument(link("b1b", key, days(1))), "{key}");
    }
    for bucket in ["", "b", "Bucket", "a/b", "-ab", "ü1"] {
        assert!(is_argument(link(bucket, "k", days(1))), "{bucket}");
    }
    assert!(example().create_upload_link("b1b", "k", days(7)).is_ok());
    assert!(is_argument(example().create_upload_link(
        "b1b",
        "k",
        days(8)
    )));

    let upload = |options| upload_request("b1b", "k", &options).map(|_| ());
    let options = UploadOptions::default;
    assert!(upload(options().metadata("Owner-1", "").metadata("b", "a  b")).is_ok());
    for (name, value) in [
        ("", "x"),
        ("a_b", "x"),
        ("a", "ü"),
        ("a", " x"),
        ("a", "x\ny"),
    ] {
        assert!(
            is_argument(upload(options().metadata(name, value))),
            "{name}: {value}"
        );
    }
    assert!(is_argument(upload(options().content_type("a\r\nb: c"))));
    assert!(upload(options().expires_in(days(3650))).is_ok());
    assert!(is_argument(upload(
        options().expires_in(Duration::from_secs(59))
    )));
    assert!(is_argument(upload(options().expires_in(days(3651)))));
}

#[test]
fn content_types() {
    for (key, content_type) in [
        ("a/b.PDF", "application/pdf"),
        ("a.b.txt", "text/plain; charset=utf-8"),
        ("pdf", "application/octet-stream"),
        ("a.pdf/b", "application/octet-stream"),
        ("a.pdf/pdf", "application/octet-stream"),
        ("a.", "application/octet-stream"),
    ] {
        assert_eq!(type_of(key), content_type, "{key}");
    }
}

#[test]
fn secrets_are_not_printed() {
    let admin = Admin::new("https://files.example.com", "a", EXAMPLE_KEY).unwrap();
    let new_key = crate::NewAccessKey {
        secret_key: EXAMPLE_KEY.into(),
        ..Default::default()
    };
    let list = example().list("b1b", "");
    let printed = format!("{:?} {admin:?} {new_key:?} {list:?}", example());
    assert!(
        printed.contains("files.example.com") && !printed.contains("EXAMPLEKEY"),
        "{printed}"
    );
}

#[test]
fn can_be_shared() {
    fn shared<T: Send + Sync + Clone + 'static>() {}
    shared::<Client>();
    shared::<Admin>();
    fn sendable<T: Send>(_: T) {}
    let client = example();
    sendable(client.upload("b1b", "k", "x", UploadOptions::default()));
    sendable(client.download_file("b1b", "k", "x"));
    sendable(client.list("b1b", "").next());
}

// ---------------------------------------------- against answers made up here

/// Gives one connection each of the answers and returns the requests. After an
/// answer that starts with "wait", the connection stays open.
async fn fake(answers: &'static [&'static str]) -> (Client, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let mut requests = Vec::new();
        let mut open = Vec::new();
        for answer in answers {
            let (mut connection, _) = listener.accept().await.unwrap();
            requests.push(read_request(&mut connection).await);
            let text = answer.strip_prefix("wait").unwrap_or(answer);
            connection.write_all(text.as_bytes()).await.unwrap();
            if text != *answer {
                open.push(connection);
            }
        }
        if !open.is_empty() {
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
        requests
    });
    let silence = Duration::from_millis(300);
    let connection = Connection::with_silence(&endpoint, "a".into(), "s".into(), silence).unwrap();
    (
        Client {
            connection: Arc::new(connection),
            public: None,
        },
        server,
    )
}

/// Reads no faster than a slow line, if there is much to read.
async fn read_request(connection: &mut TcpStream) -> String {
    let mut request = Vec::new();
    let mut buffer = vec![0; 1 << 20];
    loop {
        let n = connection.read(&mut buffer).await.unwrap_or(0);
        request.extend_from_slice(&buffer[..n]);
        let text = String::from_utf8_lossy(&request).into_owned();
        if n == 0 {
            return text;
        }
        if let Some((head, body)) = text.split_once("\r\n\r\n") {
            let size = head
                .split("content-length: ")
                .nth(1)
                .and_then(|s| s.lines().next());
            if body.len() >= size.map_or(0, |s| s.parse().unwrap()) {
                return text;
            }
        }
        if request.len() > 1 << 20 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    }
}

const STORED: &str =
    "HTTP/1.1 200 OK\r\netag: \"e\"\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";
const HELLO: &str = "HTTP/1.1 200 OK\r\ncontent-length: 5\r\nconnection: close\r\n\r\nhello";
const BUSY: &str = "HTTP/1.1 503 Busy\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";
const BROKEN: &str = "";
const CUT: &str = "HTTP/1.1 200 OK\r\ncontent-length: 9\r\nconnection: close\r\n\r\nhello";
const MOVED: &str = "HTTP/1.1 307 Temporary Redirect\r\nlocation: http://127.0.0.1:1/\r\n\
    content-length: 0\r\nconnection: close\r\n\r\n";

#[tokio::test]
async fn what_is_signed_is_sent() {
    let (client, server) = fake(&[HELLO, STORED]).await;
    client
        .download("b1b", "/a//b ü+?&%'()*!~#\\.txt")
        .await
        .unwrap();
    let options = UploadOptions::default().metadata("A", "x  y");
    client
        .upload("b1b", "k.txt", "hello", options)
        .await
        .unwrap();
    let requests = server.await.unwrap();
    let line = "GET /b1b//a//b%20%C3%BC%2B%3F%26%25%27%28%29%2A%21~%23%5C.txt HTTP/1.1\r\n";
    assert!(requests[0].starts_with(line), "{}", requests[0]);
    let host = client
        .connection
        .origin
        .address
        .replace("http://", "host: ");
    assert!(requests[0].contains(&host));
    assert!(
        requests[1].contains("x-amz-meta-a: x  y\r\n"),
        "{}",
        requests[1]
    );
    assert!(
        requests[1].contains("content-length: 5\r\n") && requests[1].ends_with("\r\n\r\nhello")
    );
    let signed = "SignedHeaders=content-type;host;x-amz-content-sha256;x-amz-date;x-amz-meta-a,";
    assert!(requests[1].contains(signed));
}

#[tokio::test]
async fn repeats_what_does_no_harm() {
    let (client, server) = fake(&[BUSY, BROKEN, HELLO]).await;
    assert_eq!(
        client
            .download("b1b", "k")
            .await
            .unwrap()
            .text()
            .await
            .unwrap(),
        "hello"
    );
    assert_eq!(server.await.unwrap().len(), 3);

    let (client, server) = fake(&[BUSY, BROKEN, STORED]).await;
    client
        .upload("b1b", "k", "again", UploadOptions::default())
        .await
        .unwrap();
    assert!(
        server
            .await
            .unwrap()
            .iter()
            .all(|request| request.ends_with("\r\n\r\nagain"))
    );

    let (client, server) = fake(&[BUSY, BUSY, BUSY]).await;
    let error = client.get_info("b1b", "k").await.unwrap_err();
    assert_eq!((error.status(), error.code()), (Some(503), Some("Unknown")));
    server.await.unwrap();

    // Only one connection is answered; another attempt would find nobody.
    let (client, _server) = fake(&[BUSY]).await;
    let options = UploadOptions::default().overwrite(false);
    let error = client.upload("b1b", "k", "x", options).await.unwrap_err();
    assert_eq!(error.status(), Some(503));

    let (client, _server) = fake(&[BUSY]).await;
    let options = UploadOptions::default().size(2);
    let error = client
        .upload("b1b", "k", stream(&["ab"]), options)
        .await
        .unwrap_err();
    assert_eq!(error.status(), Some(503));

    let (client, _server) = fake(&[BUSY]).await;
    let admin = Admin::new(&client.connection.origin.address, "a", "s").unwrap();
    assert_eq!(
        admin.delete_user("x").await.unwrap_err().status(),
        Some(503)
    );
}

#[tokio::test]
async fn a_failed_connection_says_why() {
    let client = Client::new("http://127.0.0.1:1", "a", "s").unwrap();
    let options = UploadOptions::default().overwrite(false);
    let text = client
        .upload("b1b", "k", "x", options)
        .await
        .unwrap_err()
        .to_string();
    assert!(text.starts_with("the connection failed: "), "{text}");
    assert_eq!(text.matches("tcp connect error").count(), 1, "{text}");
}

#[tokio::test]
async fn redirects_are_refusals() {
    let (client, _server) = fake(&[MOVED]).await;
    assert_eq!(
        client.download("b1b", "k").await.unwrap_err().status(),
        Some(307)
    );
    let (client, _server) = fake(&[MOVED]).await;
    let error = client
        .upload("b1b", "k", "x", UploadOptions::default())
        .await
        .unwrap_err();
    assert_eq!(error.status(), Some(307));
}

#[tokio::test]
async fn a_partial_download_does_not_appear() {
    let folder = std::env::temp_dir().join(format!("noglobe-rust-{:x}", random()));
    std::fs::create_dir(&folder).unwrap();
    let left = || std::fs::read_dir(&folder).unwrap().count();
    let path = folder.join("file");

    let (client, _server) = fake(&[CUT]).await;
    let error = client.download_file("b1b", "k", &path).await.unwrap_err();
    assert!(matches!(error, Error::Connection(_)), "{error:?}");
    assert_eq!(left(), 0);

    // Cancelled in the middle.
    let (client, _server) = fake(&["waitHTTP/1.1 200 OK\r\ncontent-length: 9\r\n\r\nhello"]).await;
    let download = client.download_file("b1b", "k", &path);
    tokio::time::timeout(Duration::from_millis(150), download)
        .await
        .unwrap_err();
    assert_eq!(left(), 0);

    std::fs::remove_dir(&folder).unwrap();
}

#[tokio::test]
async fn silence_ends_a_transfer_but_length_does_not() {
    let in_time = |started: std::time::Instant| {
        let time = started.elapsed();
        time > Duration::from_millis(250) && time < Duration::from_secs(3)
    };

    // No answer to a stream, which is sent only once.
    let (client, _server) = fake(&["wait"]).await;
    let started = std::time::Instant::now();
    let options = UploadOptions::default().size(1);
    let error = client
        .upload("b1b", "k", stream(&["a"]), options)
        .await
        .unwrap_err();
    assert!(
        matches!(error, Error::Connection(_)) && in_time(started),
        "{error:?}"
    );

    // In the middle of a download.
    let (client, _server) = fake(&["waitHTTP/1.1 200 OK\r\ncontent-length: 9\r\n\r\nhello"]).await;
    let answer = client.download("b1b", "k").await.unwrap();
    let started = std::time::Instant::now();
    let error = Error::from(answer.bytes().await.unwrap_err());
    assert!(
        matches!(error, Error::Connection(_)) && in_time(started),
        "{error:?}"
    );

    // A slow line, and longer than the limit in all.
    let (client, server) = fake(&[STORED]).await;
    let started = std::time::Instant::now();
    let large = "x".repeat(24 << 20);
    let options = UploadOptions::default().overwrite(false);
    client
        .upload("b1b", "k", large.clone(), options)
        .await
        .unwrap();
    assert!(
        started.elapsed() > Duration::from_millis(400),
        "too fast to prove anything"
    );
    assert!(server.await.unwrap()[0].ends_with(&large));
}

#[tokio::test]
async fn admin_paths_are_complete() {
    let admin = Admin::new("http://127.0.0.1:1", "a", "s").unwrap();
    for name in ["", ".", ".."] {
        assert!(is_argument(admin.get_user(name).await), "{name:?}");
    }
    for path in ["buckets", "/buckets?a=b", "/a b", "/buckets/ü"] {
        assert!(
            is_argument(admin.request(Method::GET, path, &[], None).await),
            "{path}"
        );
    }
    assert_eq!(
        path("/a/{name}/b/{policy}", &["{policy}", "ü/1"]),
        "/a/%7Bpolicy%7D/b/%C3%BC%2F1"
    );
}

/// A body of these pieces, without a length.
fn stream(pieces: &'static [&'static str]) -> Body {
    struct Pieces(std::slice::Iter<'static, &'static str>);

    impl http_body::Body for Pieces {
        type Data = Bytes;
        type Error = std::convert::Infallible;

        fn poll_frame(
            mut self: Pin<&mut Self>,
            _: &mut Context<'_>,
        ) -> Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
            Poll::Ready(
                self.0
                    .next()
                    .map(|piece| Ok(Frame::data(Bytes::from_static(piece.as_bytes())))),
            )
        }

        fn size_hint(&self) -> SizeHint {
            SizeHint::default()
        }
    }

    Body::wrap(Pieces(pieces.iter()))
}

#[tokio::test]
async fn a_stream_has_the_length_it_promises() {
    let sent = |pieces: &'static [&'static str], size: Option<u64>| async move {
        let (client, server) = fake(&[STORED]).await;
        let options = UploadOptions {
            size,
            ..Default::default()
        };
        let result = client.upload("b1b", "k", stream(pieces), options).await;
        drop(client);
        // If nothing was sent, the server still waits for a connection.
        let request = tokio::time::timeout(Duration::from_millis(500), server).await;
        let body = request.ok().and_then(|r| r.ok()).and_then(|r| {
            r[0].split_once("\r\n\r\n")
                .map(|(_, body)| body.to_string())
        });
        (result, body.unwrap_or_default())
    };
    let (result, body) = sent(&["ab", "", "c", ""], Some(3)).await;
    assert_eq!(
        (result.unwrap().etag.as_str(), body.as_str()),
        ("\"e\"", "abc")
    );
    assert!(sent(&[], Some(0)).await.0.is_ok());
    for (pieces, size) in [
        (&["ab", "c"][..], None),
        (&["ab", "c"], Some(4)),
        (&["ab", "c"], Some(2)),
        (&["abc"], Some(2)),
        (&["a"], Some(0)),
    ] {
        let (result, body) = sent(pieces, size).await;
        assert!(is_argument(result), "{pieces:?} {size:?}");
        assert!(
            body.len() < size.unwrap_or(1).max(1) as usize,
            "{pieces:?} {size:?}: {body}"
        );
    }
}


#[test]
fn upload_form_of_the_test_vector() {
    let now = from_iso("2026-01-02T03:04:05Z").unwrap();
    let options = UploadFormOptions {
        key_prefix: "customer-42/".into(),
        max_bytes: Some(1_048_576),
        expires_in: Some(days(1)),
        content_type: Some("image/png".into()),
    };
    let form = example().upload_form_at("uploads", &options, now).unwrap();
    assert_eq!(form.url, "https://files.example.com/uploads");
    let field = |name: &str| {
        form.fields
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
            .unwrap_or("")
    };
    assert_eq!(field("key"), "customer-42/${filename}");
    assert_eq!(field("x-amz-credential"), "AKIAIOSFODNN7EXAMPLE/20260102/us-east-1/s3/aws4_request");
    assert_eq!(field("Content-Type"), "image/png");
    assert_eq!(
        field("x-amz-signature"),
        "a4c4cce71f3f1612335bc5dd39c156923fc9587445ba6fc05892b0f7ec158265"
    );
    // The access key must never appear in the form.
    assert!(!form.fields.iter().any(|(_, v)| v.contains(EXAMPLE_KEY)));
}
