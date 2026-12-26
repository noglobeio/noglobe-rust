# Links

A link lets somebody who has no account and no key open one file, or upload one, for a limited time.
S3 calls this a presigned address.

The library calculates a link from your access key. It asks nobody, so you can make as many as you
like, and making one takes no time. It also means that the library cannot say whether the file exists.

The examples are functions that take a `Client`, made as in
[Getting started](Getting-started.md#4-the-program).

## A link to download

```rust
use std::time::Duration;

use noglobe::{Client, Error, LinkOptions, UploadOptions};

const DAY: Duration = Duration::from_secs(86_400);

async fn link(storage: &Client) -> Result<(), Error> {
    let key = "2026/12/customer-1842.pdf";
    storage.upload("statements", key, "%PDF-1.7", UploadOptions::default()).await?;

    let link = storage.create_link("statements", key, 30 * DAY, LinkOptions::default())?;
    println!("{link}");
    Ok(())
}
```

- The time is 1 second to 366 days, in whole seconds, and starts now. Otherwise the error is
  `Error::Argument`.
- The link can be opened as often as somebody likes.
- It shows what is stored under this key at that moment. If you replace the file, the same link opens
  the new one.
- The access key needs `s3:GetObject`. If it lacks this, the link is made all the same and
  does not work.
- It works for `GET` only. A program that asks with `HEAD` first gets 403.
- Somebody who opens a link that has ended, or whose file is gone, sees a page saying that it does
  not work any more. The status is 403, or 404 if the key may list the bucket and the file is
  missing.

What a link protects, and what it does not, is under
[Send a file to a customer](Send-a-file-to-a-customer.md#what-the-link-protects-and-what-it-does-not).
Remember that bucket and key can be read in it: no names or account numbers in keys.

## The name of the saved file

A browser shows a PDF or a picture. With `download_as` it saves the file instead, under this name:

```rust
use std::time::Duration;

use noglobe::{Client, Error, LinkOptions, UploadOptions};

const DAY: Duration = Duration::from_secs(86_400);

async fn link(storage: &Client) -> Result<(), Error> {
    let key = "2026/12/customer-1842.pdf";
    storage.upload("statements", key, "%PDF-1.7", UploadOptions::default()).await?;

    let options = LinkOptions::default().download_as("Çıxarış 2026-12.pdf");
    let link = storage.create_link("statements", key, 30 * DAY, options)?;
    println!("{link}");
    Ok(())
}
```

All letters are allowed. The name is readable in the link too.

## Another address for people

Often the application reaches the storage inside the network, as `http://storage.internal:9000`,
and people from outside, as `https://files.example.com`. Then give both. Links get the second one:

```rust
use std::{env, error::Error, time::Duration};

use noglobe::{Client, LinkOptions};

fn main() -> Result<(), Box<dyn Error>> {
    let storage = Client::new(
        "http://storage.internal:9000",
        env::var("NOGLOBE_ACCESS_KEY")?,
        env::var("NOGLOBE_SECRET_KEY")?,
    )?
    .with_public_endpoint("https://files.example.com")?;

    let minute = Duration::from_secs(60);
    let key = "2026/12/customer-1842.pdf";
    println!("{}", storage.create_link("statements", key, minute, LinkOptions::default())?);
    Ok(())
}
```

The host is part of the signature. Replacing the address in a finished link makes it invalid, and a
proxy in front of the server must pass the `Host` header on unchanged.

## A link to upload

`create_upload_link` makes an address that takes one file with `PUT`, for 1 second to 7 days. The
access key needs `s3:PutObject`.

```rust
use std::time::Duration;

use noglobe::{Client, Error};

fn link(storage: &Client) -> Result<(), Error> {
    let time = Duration::from_secs(600);
    let address = storage.create_upload_link("statements", "inbox/scan.pdf", time)?;
    println!("PUT {address}");
    Ok(())
}
```

- Whoever has it can store under this key, and until it ends also again. You choose the key; make a
  new one for each upload.
- The server takes any content up to 5 GiB. Look at the size and the content before you use
  the file.
- The content type is the one that the sender gives. The library cannot take it from the key here.
- The file stays until somebody deletes it. Set a
  [lifecycle rule](Administration.md#delete-old-files-by-a-rule) for the folder, so that forgotten
  uploads disappear.

## Upload directly from a browser

The file goes from the browser to the storage and not through your application. The page asks your
application for an address and sends the file there.

The application, with axum:

```rust
use std::{env, time::Duration};

use axum::{Json, Router, extract::State, http::StatusCode, routing::post};
use noglobe::{Admin, Client, CorsRule, SetBucketCorsRequest};
use serde_json::{Value, json};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (access_key, secret_key) = (env::var("NOGLOBE_ACCESS_KEY")?, env::var("NOGLOBE_SECRET_KEY")?);
    let storage = Client::new("https://files.example.com", &access_key, &secret_key)?;

    // Once is enough. It can also be done in the console, see below.
    let admin = Admin::new("https://console.example.com", &access_key, &secret_key)?;
    let rule = CorsRule {
        origins: vec!["https://app.example.com".into()],
        methods: vec!["PUT".into()],
        headers: Some(vec!["content-type".into()]),
        ..Default::default()
    };
    admin.set_bucket_cors("statements", &SetBucketCorsRequest { rules: vec![rule] }).await?;

    let app = Router::new().route("/upload-address", post(upload_address)).with_state(storage);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn upload_address(State(storage): State<Client>) -> Result<Json<Value>, StatusCode> {
    // Check here who asks. Take the key from your database, not from the browser.
    let key = "inbox/4711";
    match storage.create_upload_link("statements", key, Duration::from_secs(600)) {
        Ok(address) => Ok(Json(json!({ "address": address }))),
        Err(_) => Err(StatusCode::INTERNAL_SERVER_ERROR),
    }
}
```

It needs `cargo add axum serde_json` besides noglobe-client and tokio.

The page, with a `File` from an `<input type="file">`:

```js
async function send(file) {
  const answer = await fetch("/upload-address", { method: "POST" });
  const { address } = await answer.json();
  const stored = await fetch(address, {
    method: "PUT",
    headers: { "content-type": file.type },
    body: file,
  });
  if (!stored.ok) throw new Error(`the upload failed: ${stored.status}`);
}
```

**The CORS rule.** A browser sends a file to another address only if the server there allows it for
your page. That is what the rule is for: `origins` is the address of your page, without a path.
Without it the browser reports a CORS error and sends nothing. In the console the rules are on the
page of the bucket under **Settings**. The rule gives nobody access; the link does.

`set_bucket_cors` replaces all rules of the bucket. It needs a key that may change them
(`s3:PutBucketCors`); the key of an application usually cannot and should not.

The program and the script above were run against a server, and the server's answers to the question
that a browser asks first were checked. They were not run in a browser itself.

## Ending a link early

A single link cannot be taken back, because the server does not know about it. You can

- **delete the file**: every link to it stops at once;
- **store it under another key** and delete the old one, if the file itself is still needed;
- **disable the access key**, in the console or with
  [`set_access_key_status`](Administration.md#all-calls): every link made with it stops, and so does
  the application, until it gets a new key.

So give each application its own key, and make links that live as short as possible.
