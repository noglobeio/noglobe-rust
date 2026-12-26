# noglobe for Rust

[noglobe](https://noglobe.io) is open-source object storage for your own servers, with an
S3-compatible API and a web console. With this library an application stores files, gives
people links to them that end by themselves, and administers the storage.

Rust 1.85 or newer. Asynchronous, with [tokio](https://tokio.rs) and `reqwest`. The package is
`noglobe-client`, in the code it is `noglobe`.

```sh
cargo add noglobe-client
cargo add tokio --features macros,rt-multi-thread
```

## Send a file to a customer

Store a statement for 90 days and mail a link that works for 30:

```rust
use std::time::Duration;

use noglobe::{Client, Error, LinkOptions, UploadOptions};

const DAY: Duration = Duration::from_secs(86_400);

async fn statement(pdf: Vec<u8>, access_key: &str, secret_key: &str) -> Result<String, Error> {
    let storage = Client::new("https://files.example.com", access_key, secret_key)?;

    let options = UploadOptions::default().expires_in(90 * DAY);
    storage.upload("statements", "2026/12/customer-1842.pdf", pdf, options).await?;

    let options = LinkOptions::default().download_as("Statement December 2026.pdf");
    let link = storage.create_link("statements", "2026/12/customer-1842.pdf", 30 * DAY, options)?;
    // Put the link into the mail. It opens without an account or a password.
    Ok(link)
}
```

Files are private: only this link opens this one file, as often as the customer likes. After
30 days the link ends, after 90 days the server deletes the file. Whoever has the link can open
it, so send it only to the customer; to end it earlier, delete the file or disable the key.

Create the key in the console under **Access keys**, with a policy that allows only what the
application does:

```json
{ "Version": "2012-10-17",
  "Statement": [{ "Effect": "Allow", "Action": ["s3:PutObject", "s3:GetObject"], "Resource": "arn:aws:s3:::statements/*" }] }
```

## Files

```rust
use std::time::Duration;

use noglobe::{Client, Error, UploadOptions};

async fn files(storage: &Client) -> Result<(), Error> {
    storage.upload_file("photos", "cat.jpg", "/tmp/cat.jpg", UploadOptions::default()).await?;
    storage.download_file("photos", "cat.jpg", "/tmp/copy.jpg").await?;

    let text = storage.download("notes", "todo.txt").await?.text().await?;
    let info = storage.get_info("notes", "todo.txt").await?;
    println!("{text}: {} bytes, ends at {:?}", info.size, info.expires_at);
    if storage.exists("notes", "old.txt").await? {
        storage.delete("notes", "old.txt").await?;
    }

    let mut photos = storage.list("photos", "2026/");
    while let Some(file) = photos.next().await? {
        println!("{} {}", file.key, file.size);
    }

    // A browser can send a file directly: fetch(address, { method: "PUT", body: file })
    let time = Duration::from_secs(600);
    let address = storage.create_upload_link("photos", "from-browser.jpg", time)?;
    println!("{address}");
    Ok(())
}
```

`upload` takes a string, bytes, or a stream as `Body::wrap_stream(stream)` with its `size`.
Options: `content_type`, `metadata`, `expires_in`, `overwrite(false)`. `download` gives a
`reqwest::Response`; read large files from it with `chunk()` or `bytes_stream()`. One upload is
at most 5 GiB; for larger files use an S3 SDK with the same address and key.

## Administration

```rust
use noglobe::{Admin, CreateAccessKeyRequest, CreateBucketRequest, CreateUserRequest, Error};

async fn administration(access_key: &str, secret_key: &str) -> Result<(), Error> {
    let admin = Admin::new("https://console.example.com", access_key, secret_key)?;

    let bucket = CreateBucketRequest { name: "statements".into(), ..Default::default() };
    admin.create_bucket(&bucket).await?;
    let policies = Some(vec!["ReadOnly".into()]);
    let user = CreateUserRequest { name: "billing".into(), policies, ..Default::default() };
    admin.create_user(&user).await?;
    let job = CreateAccessKeyRequest { description: Some("billing job".into()), ..Default::default() };
    let key = admin.create_access_key("billing", &job).await?;
    println!("{}", key.access_key_id);
    Ok(())
}
```

Names in the path come first, everything else in one struct. For users, keys, policies and the
cluster the access key needs a policy of its own that allows the `iam:` or `admin:` actions.

## Good to know

- There is nothing to open or close: each request is signed with the access key. Keep the
  secret key on the server, never in a web page. Make one `Client` and clone it for your tasks;
  the clones share their connections.
- What the server refuses is `Error::Refused` with `status`, a stable `code` such as `NoSuchKey`
  or `AccessDenied`, and a `request_id` to find it in the server's log. `Error::Connection` is a
  server that cannot be reached, `Error::Argument` a wrong argument.
- Broken connections and overloaded servers are tried again, up to three times.
- A certificate of your own authority:
  `Client::new(…)?.with_ca_certificates(std::fs::read("ca.pem")?)?`. What the system trusts is
  trusted anyway. `Admin` has the same.
- If people reach the storage under another address than the application, give it to
  `with_public_endpoint`: it is used in links.

## More

- [Using noglobe from applications](https://noglobe.io/docs/clients.html)
- [All calls of the management API](https://noglobe.io/docs/api-reference.html)
- [Start a server](https://noglobe.io/docs/quick-start.html) to try it

Version 0.5 of the library needs noglobe 0.5. The API may still change until noglobe 1.0.

## Licence

[Apache-2.0](https://github.com/noglobeio/noglobe-rust/blob/main/LICENSE). The code is written in the
[noglobe repository](https://github.com/noglobeio/noglobe/tree/main/clients); please open
issues and pull requests there.
