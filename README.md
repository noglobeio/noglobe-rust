# noglobe client for Rust

[noglobe](https://noglobe.io) is open-source object storage for your own servers, with an
S3-compatible API and a web console. This library is for its management API: buckets,
users, access keys, policies, replication, the cluster. It covers everything the console
can do.

## Install

Rust 1.85 or newer. Asynchronous, on top of `reqwest` with rustls.

```toml
[dependencies]
noglobe-client = { git = "https://github.com/noglobeio/noglobe-rust" }
```

## Example

```rust
use noglobe_client::{Client, CreateBucketRequest, CreateKeyRequest, SecondFactor};

let c = Client::new("https://storage.example.com")?;
c.login("admin", &password, Some(&SecondFactor::Secret(totp_secret))).await?;

c.create_bucket(&CreateBucketRequest { name: "photos".into(), versioning: Some(true), ..Default::default() }).await?;
let key = c.create_key("website", &CreateKeyRequest::default()).await?;
let s3 = c.s3_settings(&key, "us-east-1");

c.logout().await?;
```

Applications that store objects should use `aws-sdk-s3`; `s3_settings()` returns what it
needs.

## Good to know

- Every call of the console API has a method.
- A refusal is `Error::Refused` with `status` and a stable `code`; `error.code()`
  returns `Some("AccessDenied")` and the like.
- Pass uploads as bytes or strings, whose length is known. `get_object` returns the
  `reqwest::Response` to read from.

`src/calls.rs` is generated in the noglobe repository (`node clients/generate.mjs`).
Tests against a fresh server: `NOGLOBE_TEST_ADDRESS=... NOGLOBE_TEST_PASSWORD=... cargo test`

## More

- [Using noglobe from applications](https://noglobe.io/docs/clients.html)
- [The management API](https://noglobe.io/docs/console-api.html) and
  [all of its calls](https://noglobe.io/docs/api-reference.html)
- [Start a server](https://noglobe.io/docs/quick-start.html) to try it

The version of the library follows its own count; it works with noglobe 0.4. The API may
still change until noglobe 1.0.

## Licence

[Apache-2.0](LICENSE). The code is written in the
[noglobe repository](https://github.com/noglobeio/noglobe/tree/main/clients); please open
issues and pull requests there.
