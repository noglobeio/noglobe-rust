# Errors and retries

Every method returns `Result<_, noglobe::Error>`.

## The error type

```rust
use noglobe::{Client, Error};

async fn read(storage: &Client) -> Result<(), Error> {
    match storage.download("statements", "2026/11/customer-1842.pdf").await {
        Ok(file) => println!("{} bytes", file.bytes().await?.len()),
        Err(Error::Refused { status: 404, .. }) => println!("there is no statement for November"),
        Err(Error::Refused { status, code, message, request_id }) => {
            eprintln!("refused: {status} {code}: {message} (request {request_id})");
        }
        Err(Error::Connection(cause)) => eprintln!("try again later: {cause}"),
        Err(error) => return Err(error),
    }
    Ok(())
}
```

| Kind | Meaning | Usual reaction |
|---|---|---|
| `Refused { status, code, message, request_id }` | the server has answered with no | look at the `code` |
| `Connection(cause)` | no connection, it broke, or 60 seconds without any data | try again later |
| `Argument(text)` | something in the call is wrong, such as an empty key; nothing was stored | correct the program |
| `Io(io::Error)` | a file of this computer, or the stream to upload, could not be read or written | look at the file |
| `Answer(text)` | the answer is not one of noglobe | is the address right? Does it lead to another server or to a login page? |

More kinds may be added, so a `match` needs a last arm `Err(error) => …`.

- `error.code()` and `error.status()` give the code and the HTTP status of a refusal, and `None` for
  everything else. This is handy in a condition: `error.code() == Some("PreconditionFailed")`.
- `code` is stable: compare it, not the `message`, which is for people and may change.
- `request_id` finds the request in the server's log. Have it in yours. It is empty for calls of
  `Admin`.
- `{}` prints one line with everything that is known, for example
  `the connection failed: error sending request for url (…): client error (Connect): tcp connect error: Connection refused (os error 61)`.

Neither the secret key nor a signature is in an error or in `{:?}` of a `Client`. Links do carry a
signature: do not write them into logs.

`noglobe::Error` works with `?` in functions that return `Box<dyn std::error::Error>` or
`anyhow::Error`. Errors of `reqwest` while you read a download become `Connection` with `?`.

## Usual codes

| Status | Code | Cause | Remedy |
|---|---|---|---|
| 404 | `NoSuchKey` | there is no such file, or it has ended | |
| 404 | `NotFound` | the same from `get_info`, whose answer has no details; also a missing bucket | |
| 404 | `NoSuchBucket` | there is no such bucket | make it; look at the spelling |
| 403 | `AccessDenied` | the policy of the key or of its user does not allow this; the key is disabled; or a **missing file**, if the key may not list the bucket | in the console, the **Policy simulator** says which rule decides; allow `s3:ListBucket` |
| 403 | `SignatureDoesNotMatch` | the secret key is wrong, or a proxy changes the `Host` header or the path | |
| 403 | `InvalidAccessKeyId` | the server does not know the access key | is it the right server? Was the key deleted? |
| 403 | `RequestTimeTooSkewed` | the clock of this computer is off by more than 15 minutes | synchronise the clock |
| 400 | `AuthorizationHeaderMalformed` | the server has another region | [`with_region`](Configuration.md#options) |
| 412 | `PreconditionFailed` | `overwrite(false)`, and there is a file already | |
| 400 | `KeyTooLongError` | the key is longer than 1024 bytes | |
| 400 | `MetadataTooLarge` | too much metadata | |
| 409 | `BucketAlreadyOwnedByYou` | `create_bucket`: it exists already | |
| 409 | `BucketNotEmpty` | `delete_bucket`: there are still files, or older versions of them | |
| 404 | `NoSuchEntity` | `Admin`: there is no such user, group or policy | |
| 400 | `MalformedPolicy` | the policy has a mistake; the message says where | |
| 503 | `SlowDown` | the server is overloaded | the library has tried three times; come back later |
| 507 | `InsufficientStorage` | the disks are full | |

`get_info` and `exists` learn only the status, so every 403 is `AccessDenied` there. To see the
exact reason call `download`.

A redirect is a `Refused` with its status, for example 307. The library does not follow it, because
the signature is valid for one address only. Give the final address as endpoint.

## What is repeated

The library tries up to three times, after about 0.2 and 0.6 seconds, when

- no connection was made, or it broke before the answer,
- the server answered 500, 502, 503 or 504,

and when a second attempt does no harm:

| Call | Repeated |
|---|---|
| `download`, `get_info`, `exists`, `list`, `delete` | yes |
| `upload` from memory, `upload_file` | yes |
| `upload` with `overwrite(false)` | no: the second attempt could find the file of the first |
| `upload` of a stream | no: it can be read only once |
| `Admin`: calls that read | yes |
| `Admin`: calls that change something | no |
| reading a download after it has begun | no |

So you need no loop of your own for short interruptions. For longer ones let the whole job run again
later, as in [Send a file to a customer](Send-a-file-to-a-customer.md#why-it-is-safe-to-run-twice).

## Time limits

- 10 seconds to make a connection.
- 60 seconds without any data in either direction. A slow transfer that moves is never cut off,
  however long it takes.

Both are fixed, and each attempt has its own. If you need an answer earlier, put a limit around the
call. When it is over, the call is cancelled:

```rust
use std::time::Duration;

use noglobe::{Client, Error};
use tokio::time::timeout;

async fn quickly(storage: &Client) -> Result<(), Error> {
    match timeout(Duration::from_secs(5), storage.exists("statements", "hello.txt")).await {
        Ok(answer) => println!("{}", answer?),
        Err(_) => println!("no answer within 5 seconds"),
    }
    Ok(())
}
```

A cancelled upload may or may not have been stored; a cancelled `download_file` leaves no file.
