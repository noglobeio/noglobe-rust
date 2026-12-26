# Upgrading from 0.4

Version 0.5 is a new library. It needs a noglobe server of version 0.5 or newer. The library 0.4 goes
on working with such a server, so upgrade the server first, and then one program after the other.

## Why there is no login any more

The old library signed in like a person: name, password, a code of the second factor, and a session
that had to be closed. A program has no second factor, and storing the password and the TOTP secret
of an administrator in it was a risk.

Now a program has an **access key** and signs each request with it. The key has a policy that allows
only what the program does. There is nothing to open, to renew or to close, and one key can be
switched off without the others.

The old library was for administration only; for files one needed an S3 SDK. Now there are two types:

- `Client` for files and links,
- `Admin` for administration.

## Step by step

1. Upgrade the server to 0.5.
2. Make the keys. For files: on the page of the bucket, **Connect an application**. For
   administration: a [key with a policy of its own](Administration.md#the-key-it-needs).
3. Change the dependency:

   ```sh
   cargo add noglobe-client@0.5
   ```

4. Replace `noglobe_client::` by `noglobe::`. The package keeps its name, only the name in the code
   is shorter.
5. Replace `Client` by `Admin` where the program administers. Remove `login`, `logout` and everything
   about the second factor.
6. Change the names from the tables below. The compiler finds the places.
7. Replace the S3 SDK by `Client` if you like. It can also stay; nothing changes for it.
8. Take the password and the TOTP secret out of the configuration of the program. If the account was
   only for the program, disable it.

Before:

```rust,ignore
use noglobe_client::{Client, CreateBucketRequest, SecondFactor};

let c = Client::new("https://console.example.com")?;
c.login("admin", &password, Some(&SecondFactor::Secret(totp_secret))).await?;
c.create_bucket(&CreateBucketRequest { name: "photos".into(), ..Default::default() }).await?;
c.logout().await?;
```

After:

```rust
use std::{env, error::Error};

use noglobe::{Admin, CreateBucketRequest};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let admin = Admin::new(
        "https://console.example.com",
        env::var("NOGLOBE_ACCESS_KEY")?,
        env::var("NOGLOBE_SECRET_KEY")?,
    )?;
    let photos = CreateBucketRequest { name: "photos".into(), ..Default::default() };
    admin.create_bucket(&photos).await?;
    Ok(())
}
```

## Files

| 0.4, `Client` | 0.5, `Client` |
|---|---|
| `put_object(bucket, &PutObjectRequest { key, overwrite }, data)` | [`upload(bucket, key, data, options)`](Files.md#upload-from-memory) |
| `get_object(bucket, &GetObjectRequest { key, .. })` | [`download(bucket, key)`](Files.md#download) |
| `get_object_details` | [`get_info`](Files.md#what-the-server-knows-about-a-file) |
| `list_objects`, one folder and one page at a time | [`list`](Files.md#list), everything under a prefix |
| `begin_upload`, `upload_part`, `complete_upload` | `upload_file` or `upload`, up to 5 GiB; above that an S3 SDK |
| `s3_settings` | gone: an S3 SDK takes the same address, region and key |

Two things behave differently:

- **`overwrite` was `false` if you did not say anything, and is `true` now.** For the old behaviour
  write `UploadOptions::default().overwrite(false)`.
- The code of the error is then `PreconditionFailed` and not `ObjectExists`.

## Administration

These calls have new names. Their `Request` and `Result` types changed in the same way:
`PutPolicyRequest` is now `SetPolicyRequest`.

| 0.4, `Client` | 0.5, `Admin` |
|---|---|
| `put_bucket_policy` | `set_bucket_policy` |
| `put_bucket_lifecycle` | `set_bucket_lifecycle` |
| `put_bucket_tags` | `set_bucket_tags` |
| `put_bucket_cors` | `set_bucket_cors` |
| `put_bucket_notifications` | `set_bucket_notifications` |
| `put_bucket_replication` | `set_bucket_replication` |
| `put_target` | `update_target` |
| `put_object_tags` | `set_object_tags` |
| `undelete_object` | `restore_deleted_object` |
| `set_public` | `set_public_access` |
| `create_link` | `create_share_link`; most programs want [`Client::create_link`](Links.md) |
| `end_link` | `delete_share_link` |
| `list_uploads` | `list_unfinished_uploads` |
| `end_session` | `delete_session` |
| `list_user_keys` | `list_user_access_keys` |
| `create_key` | `create_access_key` |
| `set_key_status` | `set_access_key_status` |
| `delete_key` | `delete_access_key` |
| `list_all_keys` | `list_access_keys` |
| `list_all_sessions` | `list_sessions` |
| `put_policy` | `set_policy` |
| `check_policy` | `validate_policy` |
| `simulate` | `simulate_policy` |
| `put_identity_provider` | `update_identity_provider` |
| `check_disks` | `start_disk_check` |
| `rebalance` | `set_rebalancing` |
| `call`, `call_empty` | [`request`](Administration.md#everything-else-request) |

All others kept their names. `delete_objects` now returns `deleted` and `more`.

Gone without a successor, because they belong to somebody who signs in: `login`, `logout`,
`SecondFactor`, `totp`, `start_mfa_enrollment`, `finish_mfa_enrollment`, `get_session`,
`change_password`, `list_sign_in_providers`. `with_http` is gone too; for a certificate of your own
authority there is
[`with_ca_certificates`](Configuration.md#certificates-of-your-own-authority).

## Errors

| 0.4 | 0.5 |
|---|---|
| `Error::Refused { status, code, message }` | has a `request_id` too |
| `Error::Transport` | `Error::Connection` |
| `Error::Answer(serde_json::Error)` | `Error::Answer(String)` |
| `Error::Address` | `Error::Argument` |
| `Error::Secret` | gone |
| | `Error::Io` for files of this computer |

The library now repeats some requests by itself, see
[Errors and retries](Errors-and-retries.md#what-is-repeated).
