# Getting started

At the end of this page a program has stored a PDF and printed a link that opens it.

## 1. A server

If you have none yet, [start one](https://noglobe.io/docs/quick-start.html) on your computer. Its
address is then `http://localhost:9000`. The examples here use `https://files.example.com`; put
your address in its place.

## 2. A bucket and a key

In the web console, which is at the same address:

1. Open **Buckets**, choose **Create bucket** and call it `statements`. A new bucket is private:
   nobody can read it without a key.
2. On the page of the bucket choose **Connect an application**. Enter a name, for example
   `statement mailer`.
3. Under **It may** leave **Store files** and **Read files and create links to them** ticked, and
   tick **List all files** too. Without it, the server does not say whether a file is missing, see
   [below](#what-to-check-when-it-does-not-work).
4. Choose **Create key**. The console shows the access key and the secret key. The secret key is
   shown only now.

The key works for this bucket only. Give every application its own, so that you can switch one off
without the others.

## 3. A project

```sh
cargo new statements
cd statements
cargo add noglobe-client
cargo add tokio --features macros,rt-multi-thread
```

The keys come from the environment, never from the code:

```sh
export NOGLOBE_ACCESS_KEY='the access key'
export NOGLOBE_SECRET_KEY='the secret key'
```

## 4. The program

Put any PDF into the folder as `statement.pdf`, and this into `src/main.rs`:

```rust
use std::{env, error::Error, time::Duration};

use noglobe::{Client, LinkOptions, UploadOptions};

const DAY: Duration = Duration::from_secs(86_400);

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Nothing is sent here. A wrong address or an empty key is an error at once.
    let storage = Client::new(
        "https://files.example.com",
        env::var("NOGLOBE_ACCESS_KEY")?,
        env::var("NOGLOBE_SECRET_KEY")?,
    )?;

    // Store the file. The server deletes it after 90 days.
    let options = UploadOptions::default().expires_in(90 * DAY);
    let key = "2026/12/customer-1842.pdf";
    let stored = storage.upload_file("statements", key, "statement.pdf", options).await?;
    println!("stored, etag {}", stored.etag);

    // Ask the server what it has.
    let info = storage.get_info("statements", key).await?;
    println!("{} bytes, {}", info.size, info.content_type);

    // A link for 30 days.
    let link = storage.create_link("statements", key, 30 * DAY, LinkOptions::default())?;
    println!("{link}");
    Ok(())
}
```

`cargo run` prints something like this:

```text
stored, etag "9b2cf535f27731c974343645a3985328"
48210 bytes, application/pdf
https://files.example.com/statements/2026/12/customer-1842.pdf?X-Amz-Algorithm=AWS4-HMAC-SHA256&…
```

Open the link in a browser: it shows the PDF, without an account. The address without the part
after the `?` shows nothing, because the bucket is private.

What happened:

- `upload_file` read the file twice, once for its checksum and once to send it. The content type
  came from the ending `.pdf`.
- The **etag** is a mark of the content. It changes when the content changes.
- `create_link` asked nobody. The link is calculated from the key, which is why it is not `async`.

## What to check when it does not work

| What you see | What to do |
|---|---|
| `environment variable not found` | Set both variables in the shell in which you run `cargo run` |
| `endpoint must be like https://files.example.com` | The address needs `http://` or `https://`, and no path after the host |
| `the connection failed: …` | Is the server running, and does `curl -I` reach the address from this machine? With a certificate of your own authority see [Configuration](Configuration.md#certificates-of-your-own-authority) |
| `InvalidAccessKeyId` | The access key is not known to this server |
| `SignatureDoesNotMatch` | The secret key is wrong, or a proxy in front of the server changes the `Host` header or the path |
| `AuthorizationHeaderMalformed` | The server has another region, see [Configuration](Configuration.md#options) |
| `RequestTimeTooSkewed` | The clock of your computer is off by more than 15 minutes |
| `NoSuchBucket` | The bucket does not exist. The library does not create it by itself |
| `AccessDenied` | The policy of the key does not allow this, or the bucket is another one. **Also a missing file**, if the key may not list the bucket: the server then does not say that there is none |

More codes are under [Errors and retries](Errors-and-retries.md#usual-codes).

Next: [Send a file to a customer](Send-a-file-to-a-customer.md), or [all about files](Files.md).
