# Files

Everything about files is in `noglobe::Client`. The examples here are functions that take one, made
as in [Getting started](Getting-started.md#4-the-program).

| Method | Does | Returns |
|---|---|---|
| [`upload`](#upload-from-memory) | stores bytes, text or a stream | `Uploaded` |
| [`upload_file`](#upload-a-file) | stores a file of this computer | `Uploaded` |
| [`download`](#download) | gives the content | `reqwest::Response` |
| [`download_file`](#download-into-a-file) | writes the content into a file | nothing |
| [`get_info`](#what-the-server-knows-about-a-file) | size, type, times, metadata | `ObjectInfo` |
| [`exists`](#is-there-such-a-file) | is there such a file? | `bool` |
| [`list`](#list) | files whose key starts with a text | `List` |
| [`delete`](#delete) | deletes a file | nothing |
| [`create_link`, `create_upload_link`](Links.md) | links for others | `String` |

All of them return a `Result` with `noglobe::Error`, see
[Errors and retries](Errors-and-retries.md). `list`, `create_link` and `create_upload_link` are
not `async`.

## Buckets and keys

Every method takes the bucket and the key of the file.

- A bucket name has small letters, digits, `.` and `-`.
- A key is any text of up to 1024 bytes, also with spaces and letters of all languages. The `/` in
  it makes folders in the console; for the server it is a character like others.
- A key cannot be empty, nor have `.` or `..` between slashes. That is an `Error::Argument`, and
  nothing is sent.

## Upload from memory

```rust
use noglobe::{Client, Error, UploadOptions};

async fn store(storage: &Client) -> Result<(), Error> {
    let csv = String::from("day,visitors\n2026-12-01,17\n");
    let stored =
        storage.upload("statements", "reports/visitors.csv", csv, UploadOptions::default()).await?;
    println!("{}", stored.etag);
    Ok(())
}
```

The data is a `&'static str`, `String`, `Vec<u8>`, `&'static [u8]`, `bytes::Bytes`, or a
`noglobe::Body`. A file with the same key is replaced, unless you
[forbid it](#not-overwriting).

`Uploaded` has:

| Field | Type | |
|---|---|---|
| `etag` | `String` | a mark of the content, with quotes around it |
| `version_id` | `Option<String>` | if the bucket keeps versions |
| `expires_at` | `Option<SystemTime>` | when the server deletes the file |

`UploadOptions` starts with `default()`. Each option is a method:

| Option | Without it |
|---|---|
| `content_type("application/pdf")` | taken from the [ending of the key](#content-type) |
| `metadata("name", "value")`, several times if needed | [none](#metadata) |
| `expires_in(Duration)` | the file [stays](#files-that-end) until somebody deletes it |
| `overwrite(false)` | an older file is [replaced](#not-overwriting) |
| `size(u64)` | needed only for a [stream](#upload-a-stream) |

One upload is at most 5 GiB. For larger files use an S3 SDK, which sends them in parts, with the
same address, region and key and with
[path-style addresses](https://noglobe.io/docs/clients.html#any-s3-client).

## Upload a file

```rust
use noglobe::{Client, Error, UploadOptions};

async fn store(storage: &Client) -> Result<(), Error> {
    let key = "2026/12/customer-1842.pdf";
    storage.upload_file("statements", key, "statement.pdf", UploadOptions::default()).await?;
    Ok(())
}
```

The file is read twice, once for its checksum and once to send it. It is never completely in memory.
If it cannot be read, the error is `Error::Io`.

## Upload a stream

For content that you do not want in memory and that is not a file. The server must know the
length before, so give it as `size`:

```rust
use noglobe::{Body, Client, Error, UploadOptions};

/// Copies a file without holding it in memory.
async fn copy(storage: &Client) -> Result<(), Error> {
    storage.upload("statements", "original.txt", "some text", UploadOptions::default()).await?;

    let original = storage.download("statements", "original.txt").await?;
    let size = original.content_length().expect("the server says how much comes");
    let stream = Body::wrap_stream(original.bytes_stream());
    let options = UploadOptions::default().size(size);
    storage.upload("statements", "copy.txt", stream, options).await?;
    Ok(())
}
```

`Body::wrap_stream` takes every `Stream` of `Result`s with bytes. An open `tokio::fs::File` can be
given as it is, with its length as `size`.

- If the stream is longer or shorter than `size`, or without a `size`, the error is
  `Error::Argument`. If the stream itself fails, it is `Error::Io`. In both cases nothing is stored.
- A stream can be read only once. After a broken connection the library cannot send it again, so
  you get the error at once.

## Content type

The content type tells a browser what a file is. If you give none, the ending of the key decides:

| Ending | Content type |
|---|---|
| `pdf` | `application/pdf` |
| `txt`, `csv`, `html` | `text/plain`, `text/csv`, `text/html`, each with `; charset=utf-8` |
| `json`, `xml`, `zip` | `application/json`, `application/xml`, `application/zip` |
| `png`, `jpg` and `jpeg`, `gif`, `webp`, `svg` | `image/png`, `image/jpeg`, `image/gif`, `image/webp`, `image/svg+xml` |
| `mp4`, `mp3` | `video/mp4`, `audio/mpeg` |
| `docx`, `xlsx` | the types of Word and Excel |
| anything else | `application/octet-stream`, which browsers save |

## Metadata

Small notes that stay with the file:

```rust
use noglobe::{Client, Error, UploadOptions};

async fn store(storage: &Client) -> Result<(), Error> {
    let options = UploadOptions::default()
        .content_type("text/plain")
        .metadata("Run", "2026-12")
        .metadata("template", "7");
    storage.upload("statements", "notes/run", "done", options).await?;

    let info = storage.get_info("statements", "notes/run").await?;
    println!("{} {}", info.metadata["run"], info.metadata["template"]);
    Ok(())
}
```

It prints `2026-12 7`. Names have letters, digits and `-`, and come back in small letters. Values
are visible ASCII characters with spaces inside; encode other text yourself. Anything else is an
`Error::Argument`. The server refuses too much metadata with `MetadataTooLarge`.

To change metadata, upload the file again.

## Files that end

```rust
use std::time::Duration;

use noglobe::{Client, Error, UploadOptions};

const DAY: Duration = Duration::from_secs(86_400);

async fn store(storage: &Client) -> Result<(), Error> {
    let options = UploadOptions::default().expires_in(90 * DAY);
    let stored = storage.upload("statements", "export.csv", "a,b\n", options).await?;
    println!("{:?}", stored.expires_at);
    Ok(())
}
```

- The time is 60 seconds to 3650 days, in whole seconds. Otherwise the error is `Error::Argument`.
- When it is over, nobody can read the file any more, and the server deletes it soon after. No
  clean-up job is needed.
- Uploading again under the same key starts again: with the new time, or with none.
- In a bucket with versions only this version ends.
  [More about files that end](https://noglobe.io/docs/buckets-and-objects.html#files-that-end-by-themselves)

## Not overwriting

```rust
use noglobe::{Client, Error, UploadOptions};

async fn store(storage: &Client) -> Result<(), Error> {
    for text in ["first", "second"] {
        let options = UploadOptions::default().overwrite(false);
        match storage.upload("statements", "only-once.txt", text, options).await {
            Ok(_) => println!("{text}: stored"),
            Err(error) if error.code() == Some("PreconditionFailed") => {
                println!("{text}: there is a file already");
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
```

```text
first: stored
second: there is a file already
```

The server decides this, so it also holds when two programs upload at the same moment.

The library does not repeat such an upload by itself: if the connection breaks after the server has
stored the file, a second attempt would report `PreconditionFailed` for your own file. After an
`Error::Connection`, ask with `get_info` whether it is there.

## Download

```rust
use noglobe::{Client, Error, UploadOptions};

async fn read(storage: &Client) -> Result<(), Error> {
    storage.upload("statements", "hello.txt", "Hello!", UploadOptions::default()).await?;

    // All at once: text() or bytes().
    let text = storage.download("statements", "hello.txt").await?.text().await?;
    println!("{text}");

    // Piece by piece, for large files.
    let mut file = storage.download("statements", "hello.txt").await?;
    let mut size = 0;
    while let Some(piece) = file.chunk().await? {
        size += piece.len();
    }
    println!("{size} bytes");
    Ok(())
}
```

`download` returns when the server has found the file; the content comes while you read it. The
value is a [`reqwest::Response`](https://docs.rs/reqwest/0.13/reqwest/struct.Response.html), which
also has `bytes_stream()`, for example to pass a file on, and `headers()`.

If the connection breaks while you read, reading fails; you never get half a file without an error.
The library repeats only what happens before `download` returns.

## Download into a file

```rust
use noglobe::{Client, Error, UploadOptions};

async fn read(storage: &Client) -> Result<(), Error> {
    storage.upload("statements", "hello.txt", "Hello!", UploadOptions::default()).await?;
    storage.download_file("statements", "hello.txt", "hello-copy.txt").await?;
    println!("{}", std::fs::read_to_string("hello-copy.txt")?);
    Ok(())
}
```

The file appears only when it is complete, and then replaces an older one. Until then the content
is in a file beside it that ends in `.part`; it is removed when the download fails or is cancelled.
The folder must exist.

## What the server knows about a file

```rust
use noglobe::{Client, Error, UploadOptions};

async fn look(storage: &Client) -> Result<(), Error> {
    storage.upload("statements", "hello.txt", "Hello!", UploadOptions::default()).await?;
    let info = storage.get_info("statements", "hello.txt").await?;
    println!("{} bytes, {}, ends: {:?}", info.size, info.content_type, info.expires_at);
    Ok(())
}
```

It prints `6 bytes, text/plain; charset=utf-8, ends: None`. The content is not transferred.

| Field | Type | |
|---|---|---|
| `size` | `u64` | in bytes |
| `content_type` | `String` | |
| `etag` | `String` | a mark of the content |
| `last_modified` | `SystemTime` | when it was stored |
| `version_id` | `Option<String>` | if the bucket keeps versions |
| `expires_at` | `Option<SystemTime>` | when the server deletes it |
| `metadata` | `BTreeMap<String, String>` | names in small letters |

A missing file is an error with the status 404 and the code `NotFound`.

## Is there such a file?

```rust
use noglobe::{Client, Error};

async fn look(storage: &Client) -> Result<(), Error> {
    if !storage.exists("statements", "2026/11/customer-1842.pdf").await? {
        println!("there is none");
    }
    Ok(())
}
```

`false` means that the server has said so. Everything else, such as no connection, is an error.

> **The key must be allowed to list the bucket** (`s3:ListBucket`, in the console **List all
> files**). Otherwise the server answers `AccessDenied` for a missing file, so that nobody can find
> out names by trying, and `exists` returns this error instead of `false`. The same is true for
> `get_info` and `download`.

## List

```rust
use noglobe::{Client, Error, UploadOptions};

async fn show(storage: &Client) -> Result<(), Error> {
    for number in [1842, 1843] {
        let key = format!("2026/12/customer-{number}.pdf");
        storage.upload("statements", &key, "%PDF-1.7", UploadOptions::default()).await?;
    }

    let mut files = storage.list("statements", "2026/12/");
    while let Some(file) = files.next().await? {
        println!("{} {} bytes", file.key, file.size);
    }
    Ok(())
}
```

```text
2026/12/customer-1842.pdf 8 bytes
2026/12/customer-1843.pdf 8 bytes
```

The second argument is the text with which the keys start; `""` lists the whole bucket. The files
come sorted by key. The library fetches 1000 at a time, when they are needed, so you can stop early
and a large bucket does not fill the memory.

Each file is a `ListedObject` with `key`, `size`, `etag` and `last_modified`. For the rest ask
`get_info`.

After an error, `next` can be called again and goes on at the same place. The key needs
`s3:ListBucket`.

## Delete

```rust
use noglobe::{Client, Error, UploadOptions};

async fn remove(storage: &Client) -> Result<(), Error> {
    storage.upload("statements", "old.txt", "old", UploadOptions::default()).await?;
    storage.delete("statements", "old.txt").await?;
    storage.delete("statements", "old.txt").await?; // no error: it is gone already
    Ok(())
}
```

It needs `s3:DeleteObject`. In a bucket that keeps versions, the older versions stay and
the file can be [restored](Administration.md#all-calls).

To delete many files, or a whole folder, use
[`Admin::delete_objects`](Administration.md#delete-a-folder).
