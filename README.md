# noglobe client for Rust

For the management API of [noglobe](https://noglobe.io): users, policies, keys,
buckets. Asynchronous, on top of `reqwest` with rustls; Rust 1.85 or newer.

```toml
[dependencies]
noglobe-client = { git = "https://github.com/noglobeio/noglobe-rust" }
```

Applications that store objects should use `aws-sdk-s3`; `s3_settings()` returns
what it needs.

```rust
use noglobe_client::{Client, CreateBucketRequest, CreateKeyRequest, SecondFactor};

let c = Client::new("https://storage.example.com")?;
c.login("admin", &password, Some(&SecondFactor::Secret(totp_secret))).await?;

c.create_bucket(&CreateBucketRequest { name: "photos".into(), versioning: Some(true), ..Default::default() }).await?;
let key = c.create_key("website", &CreateKeyRequest::default()).await?;
let s3 = c.s3_settings(&key, "us-east-1");

c.logout().await?;
```

- Every call of the console API has a method.
- A refusal is `Error::Refused` with `status` and a stable `code`; `error.code()`
  returns `Some("AccessDenied")` and the like.
- Pass uploads as bytes or strings, whose length is known. `get_object` returns the
  `reqwest::Response` to read from.

`src/calls.rs` is generated in the noglobe repository (`node clients/generate.mjs`).
Tests against a fresh server: `NOGLOBE_TEST_ADDRESS=... NOGLOBE_TEST_PASSWORD=... cargo test`
