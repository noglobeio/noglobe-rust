# Configuration

## Options

`Client::new` and `Admin::new` take the same three things:

| | |
|---|---|
| `endpoint` | the address of the server: `https://` or `http://`, a host, if needed a port. No path, no user |
| `access_key` | the access key |
| `secret_key` | its secret key |

They check them and send nothing. What is wrong is an `Error::Argument`. The rest is optional:

| Method | For | `Client` | `Admin` |
|---|---|---|---|
| `with_region("eu-1")` | the region of the server, if it is not `us-east-1`. It is `region` in the server's configuration | yes | yes |
| `with_ca_certificates(pem)` | a [certificate of your own authority](#certificates-of-your-own-authority) | yes | yes |
| `with_public_endpoint("https://…")` | the address in links, if people use [another one](Links.md#another-address-for-people) | yes | no |

```rust
use std::{env, error::Error};

use noglobe::{Admin, Client};

fn main() -> Result<(), Box<dyn Error>> {
    let (access_key, secret_key) = (env::var("NOGLOBE_ACCESS_KEY")?, env::var("NOGLOBE_SECRET_KEY")?);

    let storage = Client::new("http://storage.internal:9000", &access_key, &secret_key)?
        .with_region("us-east-1")?
        .with_public_endpoint("https://files.example.com")?;

    let admin = Admin::new("https://console.example.com", &access_key, &secret_key)?;

    println!("{storage:?}\n{admin:?}"); // without the keys
    Ok(())
}
```

`Client` is for the S3 address and `Admin` for the address of the console. On a single server they
are the same.

The library reads no environment variables for keys or addresses and no files. Where they come from
is up to your program. Keep the secret key out of the code and out of web pages.

Options for single uploads are under [Files](Files.md#upload-from-memory), time limits under
[Errors and retries](Errors-and-retries.md#time-limits).

## Certificates of your own authority

What the operating system trusts, the library trusts too. So if the certificate of your authority is
installed there, there is nothing to do. Otherwise give it as a PEM file:

```rust
use std::{env, error::Error, fs};

use noglobe::Client;

fn main() -> Result<(), Box<dyn Error>> {
    let _storage = Client::new(
        "https://files.example.com",
        env::var("NOGLOBE_ACCESS_KEY")?,
        env::var("NOGLOBE_SECRET_KEY")?,
    )?
    .with_ca_certificates(fs::read("ca.pem")?)?;
    Ok(())
}
```

The file may have several certificates. They are trusted in addition to those of the system. It must
be the certificate of the authority, not the one of the server. Checking certificates cannot be
switched off.

If the certificate is not trusted, the call fails with `Error::Connection`, and its text says
`UnknownIssuer` or the like.

## Proxies

The library uses the proxy in the usual environment variables: `HTTPS_PROXY` for `https://`
addresses, `HTTP_PROXY` for `http://` addresses, `ALL_PROXY` for both. `NO_PROXY` is a list of hosts
that are reached directly, for example `NO_PROXY=storage.internal,127.0.0.1`. It is not possible to
set a proxy in the program.

A proxy **in front of the server** (nginx, for example) must pass on the `Host` header and the path
unchanged. Otherwise you get `SignatureDoesNotMatch`.

## Tasks and threads

Make one `Client` when the program starts, and clone it for each task. A clone is cheap, and all
clones share their connections. It can be used from many tasks and threads at the same time.

```rust
use noglobe::{Client, Error, UploadOptions};
use tokio::task::JoinSet;

async fn upload_all(storage: &Client) -> Result<(), Error> {
    let mut tasks = JoinSet::new();
    for number in 1..=20 {
        let storage = storage.clone();
        tasks.spawn(async move {
            let key = format!("many/{number}.txt");
            storage.upload("statements", &key, "text", UploadOptions::default()).await
        });
    }
    let mut stored = 0;
    while let Some(result) = tasks.join_next().await {
        result.expect("the task does not panic")?;
        stored += 1;
    }
    println!("{stored} files");
    Ok(())
}
```

For thousands of files let only some run at the same time, for example with a
[`tokio::sync::Semaphore`](https://docs.rs/tokio/latest/tokio/sync/struct.Semaphore.html).

The library needs a tokio runtime with time and network switched on; `#[tokio::main]` does that.
There is no version without `async`.

There is nothing to close. Unused connections end by themselves.

## Testing your application

**Without a server** you can test everything about links, because they are only calculated:

```rust
use std::time::Duration;

use noglobe::{Client, LinkOptions};

#[test]
fn the_link_opens_the_statement() {
    let storage = Client::new("https://files.example.com", "test-key", "test-secret").unwrap();
    let time = Duration::from_secs(60);
    let link = storage.create_link("statements", "1842.pdf", time, LinkOptions::default()).unwrap();
    assert!(link.contains("/statements/1842.pdf?"));
    assert!(link.contains("X-Amz-Expires=60"));
}
```

**With a server**, start one for the tests, as in the
[quick start](https://noglobe.io/docs/quick-start.html), and give its address and a key in the
environment. Let every test use keys of its own, and let its files end by themselves:

```rust
use std::{env, time::{Duration, SystemTime}};

use noglobe::{Client, UploadOptions};

#[tokio::test]
async fn a_statement_is_stored() {
    let Ok(endpoint) = env::var("NOGLOBE_ENDPOINT") else {
        eprintln!("skipped: NOGLOBE_ENDPOINT is not set");
        return;
    };
    let variable = |name| env::var(name).unwrap();
    let storage =
        Client::new(&endpoint, variable("NOGLOBE_ACCESS_KEY"), variable("NOGLOBE_SECRET_KEY")).unwrap();
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
    let key = format!("test-{now}/statement.pdf");

    let options = UploadOptions::default().expires_in(Duration::from_secs(300));
    storage.upload("statements", &key, "%PDF-1.7", options).await.unwrap();

    assert!(storage.exists("statements", &key).await.unwrap());
}
```

The variable `NOGLOBE_ENDPOINT` is an idea of this test, not of the library.

If you want to replace the storage in a test, put the few calls that you need behind a trait of your
own. The library has none.
