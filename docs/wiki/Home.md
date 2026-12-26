# noglobe for Rust

noglobe is a server that stores files: PDFs, pictures, exports, backups. You run it on your own
machines. Files lie in **buckets**, and each has a name, its **key**, such as
`2026/12/customer-1842.pdf`.

With this library a Rust application

- stores files and reads them again,
- lets the server delete them after a time,
- makes links with which somebody without an account can open one file,
- administers the storage: buckets, users, access keys, policies.

## What it needs

- Rust 1.85 or newer, and the [tokio](https://tokio.rs) runtime
- a noglobe server, version 0.5 or newer. [Start one](https://noglobe.io/docs/quick-start.html) on
  your computer in two minutes
- an **access key** with its **secret key**: the name and the password of a program. There is no
  login; the library signs each request with them

```sh
cargo add noglobe-client
cargo add tokio --features macros,rt-multi-thread
```

The package is called `noglobe-client`. In the code it is `noglobe`.

## The shortest useful program

```rust
use std::{env, error::Error};

use noglobe::{Client, UploadOptions};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let storage = Client::new(
        "https://files.example.com",
        env::var("NOGLOBE_ACCESS_KEY")?,
        env::var("NOGLOBE_SECRET_KEY")?,
    )?;
    storage.upload("statements", "hello.txt", "Hello!", UploadOptions::default()).await?;
    println!("{}", storage.download("statements", "hello.txt").await?.text().await?);
    Ok(())
}
```

It prints `Hello!`.

## The pages

| Page | What is in it |
|---|---|
| [Getting started](Getting-started.md) | From an empty server to the first program, and what to check when it does not work |
| [Send a file to a customer](Send-a-file-to-a-customer.md) | The whole case: a web application with axum, and a job that mails statements |
| [Files](Files.md) | Upload, download, list and delete, with all options |
| [Links](Links.md) | Links to download and to upload, also directly from a browser |
| [Administration](Administration.md) | Buckets, users, keys and policies from a program; all calls |
| [Errors and retries](Errors-and-retries.md) | What can go wrong, what the library repeats, time limits |
| [Configuration](Configuration.md) | Every option, certificates, proxies, tasks and threads, tests of your application |
| [Upgrading from 0.4](Upgrading-from-0.4.md) | Old names and new ones |

The types and methods are also on [docs.rs](https://docs.rs/noglobe-client). More about the
server: [noglobe.io/docs](https://noglobe.io/docs/).
