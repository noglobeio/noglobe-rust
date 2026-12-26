# noglobe for Rust

[![crates.io](https://img.shields.io/crates/v/noglobe-client)](https://crates.io/crates/noglobe-client)
[![docs.rs](https://img.shields.io/docsrs/noglobe-client)](https://docs.rs/noglobe-client)
[![licence](https://img.shields.io/crates/l/noglobe-client)](https://github.com/noglobeio/noglobe-rust/blob/main/LICENSE)

[noglobe](https://noglobe.io) is open-source object storage for your own servers, with an
S3-compatible API and a web console. With this library an application stores files, gives
people links to them that end by themselves, and administers the storage.

```sh
cargo add noglobe-client
cargo add tokio --features macros,rt-multi-thread
```

The package is `noglobe-client`; in the code it is `noglobe`.

## Send a file to a customer

Store a statement for 90 days and mail a link that works for 30:

```rust,no_run
use std::{env, error::Error, time::Duration};

use noglobe::{Client, LinkOptions, UploadOptions};

const DAY: Duration = Duration::from_secs(86_400);

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let storage = Client::new(
        "https://files.example.com",
        env::var("NOGLOBE_ACCESS_KEY")?,
        env::var("NOGLOBE_SECRET_KEY")?,
    )?;
    let key = "2026/12/customer-1842.pdf";

    let options = UploadOptions::default().expires_in(90 * DAY);
    storage.upload_file("statements", key, "statement.pdf", options).await?;

    let options = LinkOptions::default().download_as("Statement December 2026.pdf");
    let link = storage.create_link("statements", key, 30 * DAY, options)?;
    // Put the link into the mail. It opens without an account or a password.
    println!("{link}");
    Ok(())
}
```

Files are private: only this link opens this one file, as often as the customer likes. After
30 days the link ends, after 90 days the server deletes the file. Whoever has the link can open
it, so send it only to the customer; to end it earlier, delete the file or disable the key.

The same with axum, and as a job that is safe to run twice:
[Send a file to a customer](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Send-a-file-to-a-customer.md).

## The key

There is no login. A program has an access key and a secret key, and the library signs each
request with them. Make one in the web console: **Buckets**, your bucket, **Connect an
application**. It works for this bucket only and has a policy like this:

```json
{ "Version": "2012-10-17",
  "Statement": [
    { "Effect": "Allow", "Action": ["s3:PutObject", "s3:GetObject", "s3:DeleteObject"], "Resource": "arn:aws:s3:::statements/*" },
    { "Effect": "Allow", "Action": "s3:ListBucket", "Resource": "arn:aws:s3:::statements" }] }
```

Leave out what the program does not do; the program above needs only `s3:PutObject` and
`s3:GetObject`. Without `s3:ListBucket` the server answers `AccessDenied` for a file that does not
exist, and `exists` fails with it. Keep the secret key on the server, never in a web page.

## Files

```rust
use noglobe::{Client, Error, UploadOptions};

async fn files(storage: &Client) -> Result<(), Error> {
    let options = UploadOptions::default().metadata("author", "billing").overwrite(false);
    storage.upload("statements", "notes/todo.txt", "buy paper", options).await?;

    let text = storage.download("statements", "notes/todo.txt").await?.text().await?;
    storage.download_file("statements", "notes/todo.txt", "todo.txt").await?;
    let info = storage.get_info("statements", "notes/todo.txt").await?;
    println!("{text}: {} bytes, ends: {:?}", info.size, info.expires_at);

    let mut notes = storage.list("statements", "notes/");
    while let Some(file) = notes.next().await? {
        println!("{} {}", file.key, file.size);
    }

    if storage.exists("statements", "notes/todo.txt").await? {
        storage.delete("statements", "notes/todo.txt").await?;
    }
    Ok(())
}
```

| Method of `Client` | Does |
|---|---|
| `upload(bucket, key, data, options)` | stores bytes, text or a stream, up to 5 GiB |
| `upload_file(bucket, key, path, options)` | stores a file of this computer |
| `download(bucket, key)` | gives the content as a `reqwest::Response`: `text()`, `bytes()`, `chunk()`, `bytes_stream()` |
| `download_file(bucket, key, path)` | writes into a file, which appears only when it is complete |
| `get_info(bucket, key)` | size, content type, etag, times, metadata |
| `exists(bucket, key)` | is there such a file? |
| `list(bucket, prefix)` | all files whose key starts with `prefix`; `next()` gives one after the other |
| `delete(bucket, key)` | deletes a file; no error if there is none |
| `create_link(bucket, key, time, options)` | a link to download, for 1 second to 366 days |
| `create_upload_link(bucket, key, time)` | a link that takes one file with `PUT`, for 1 second to 7 days |

`UploadOptions` has `content_type`, `metadata`, `expires_in` (60 seconds to 3650 days),
`overwrite` and, for streams, `size`. [Details and more examples](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Files.md)

## Links

```rust
use std::time::Duration;

use noglobe::{Client, Error, LinkOptions};

fn links(storage: &Client) -> Result<(), Error> {
    let hour = Duration::from_secs(3600);
    let options = LinkOptions::default().download_as("Statement.pdf");
    println!("{}", storage.create_link("statements", "2026/12/customer-1842.pdf", hour, options)?);

    // A browser can send a file directly: fetch(address, { method: "PUT", body: file })
    let address = storage.create_upload_link("statements", "inbox/scan.pdf", hour)?;
    println!("PUT {address}");
    Ok(())
}
```

Links are calculated without asking the server. For uploads from a web page the bucket needs a CORS
rule: [Links](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Links.md#upload-directly-from-a-browser).

## Administration

```rust
use noglobe::{Admin, CreateAccessKeyRequest, CreateBucketRequest, CreateUserRequest, Error};

async fn administration(admin: &Admin) -> Result<(), Error> {
    let bucket = CreateBucketRequest { name: "photos".into(), ..Default::default() };
    admin.create_bucket(&bucket).await?;

    let policies = Some(vec!["ReadOnly".into()]);
    let user = CreateUserRequest { name: "gallery".into(), policies, ..Default::default() };
    admin.create_user(&user).await?;
    let key = admin.create_access_key("gallery", &CreateAccessKeyRequest::default()).await?;
    println!("{}", key.access_key_id); // key.secret_key comes only this once
    Ok(())
}
```

`Admin::new` takes the address of the console and a key, like `Client::new`. Names in the path come
first, everything else in one struct. For users, keys, policies and the servers the key needs a
policy of its own that names the `iam:` or `admin:` actions:
[Administration](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Administration.md),
with a table of all calls.

## Errors

```rust
use noglobe::{Client, Error};

async fn read(storage: &Client) -> Result<(), Error> {
    match storage.download("statements", "2026/11/customer-1842.pdf").await {
        Ok(file) => println!("{} bytes", file.bytes().await?.len()),
        Err(error) if error.code() == Some("NoSuchKey") => println!("there is none"),
        Err(error) => return Err(error),
    }
    Ok(())
}
```

`Error::Refused` is an answer of the server, with `status`, a stable `code`, `message` and
`request_id`. `Error::Connection` is a server that cannot be reached, `Error::Argument` a wrong
argument, `Error::Io` a problem with a local file.

Broken connections and overloaded servers are tried again, up to three times, if that does no harm.
There is no limit for the time of a whole transfer, only for 60 seconds without any data.
[Errors and retries](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Errors-and-retries.md)

## Configuration

| Method | For |
|---|---|
| `with_region` | a server whose region is not `us-east-1` |
| `with_public_endpoint` | another address in links than the one the application uses (`Client` only) |
| `with_ca_certificates` | a certificate of your own authority, as PEM. What the system trusts is trusted anyway |

Make one `Client` and clone it for your tasks; the clones share their connections. There is nothing
to close. [Configuration](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Configuration.md)
also has proxies and how to test an application that uses the library.

## Versions

- noglobe 0.5 or newer. The API may still change until noglobe 1.0.
- Rust 1.85 or newer, with tokio 1. The library uses `reqwest` 0.13 with rustls.
- The tests and all examples were run with Rust 1.101 on macOS, against a build of noglobe 0.5. Rust
  1.85 itself was not tested.

## All pages

- [Home](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Home.md)
- [Getting started](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Getting-started.md)
- [Send a file to a customer](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Send-a-file-to-a-customer.md)
- [Files](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Files.md)
- [Links](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Links.md)
- [Administration](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Administration.md)
- [Errors and retries](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Errors-and-retries.md)
- [Configuration](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Configuration.md)
- [Upgrading from 0.4](https://github.com/noglobeio/noglobe-rust/blob/main/docs/wiki/Upgrading-from-0.4.md)

About the server: [noglobe.io/docs](https://noglobe.io/docs/).

## Contributing

The code is written in the [noglobe repository](https://github.com/noglobeio/noglobe/tree/main/clients),
in the folder `clients/`; this repository is a copy of `clients/rust`. Please open issues and pull
requests there.

## Licence

[Apache-2.0](https://github.com/noglobeio/noglobe-rust/blob/main/LICENSE)
