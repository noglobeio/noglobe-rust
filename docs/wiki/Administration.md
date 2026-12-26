# Administration

`noglobe::Admin` does from a program what people do in the web console: buckets, users, groups,
access keys, policies, and the servers themselves. An application that only stores files does not
need it.

- [The key it needs](#the-key-it-needs)
- [Common tasks](#common-tasks)
- [All calls](#all-calls)
- [Everything else: request](#everything-else-request)

## The key it needs

For **buckets** any access key will do whose policies allow the action, for example
`s3:CreateBucket`.

For **people and the servers**, which are the actions that begin with `iam:` and `admin:`, a key
needs a policy of its own that names them. The key of an application never gets these rights, even if
its policy is `*`. To make such a key:

1. Sign in to the console with a second factor, as somebody who has these rights.
2. Open **My access keys** and choose **Create access key**.
3. As **Type** choose **Service account**, and enter a policy. It should name only what the program
   does. This one is enough for the examples on this page:

```json
{
  "Version": "2012-10-17",
  "Statement": [
    { "Effect": "Allow", "Action": ["s3:*"], "Resource": "*" },
    {
      "Effect": "Allow",
      "Action": [
        "iam:ListUsers", "iam:GetUser", "iam:CreateUser", "iam:CreatePolicy", "iam:AttachUserPolicy",
        "iam:CreateAccessKey", "iam:ListAccessKeys", "iam:UpdateAccessKey", "iam:SimulatePolicy"
      ],
      "Resource": "*"
    }
  ]
}
```

Such a key works without a second factor. Store it like the password of an administrator, let it
expire, and give it only to the program that administers. It cannot change the user it belongs to,
and cannot give others more than it may do itself.
[More about users and policies](https://noglobe.io/docs/users-and-policies.html)

## Make an Admin

```rust
use std::{env, error::Error};

use noglobe::Admin;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let admin = Admin::new(
        "https://console.example.com",
        env::var("NOGLOBE_ACCESS_KEY")?,
        env::var("NOGLOBE_SECRET_KEY")?,
    )?;
    for bucket in admin.list_buckets().await?.buckets {
        println!("{}: {} files, {} bytes", bucket.name, bucket.objects, bucket.bytes);
    }
    Ok(())
}
```

The address is the one of the web console. On a single server that is the same as for files.

How the calls are built:

- Names that say what is meant come first: the bucket, the user, the key.
- Everything else is in one struct, called like the method with `Request` at the end. Fields that may
  be left out are `Option`s, so write what you need and end with `..Default::default()`.
- Times in answers are seconds since 1970, as `i64`.

The next examples are functions that take an `Admin`.

## Common tasks

### Make a bucket

```rust
use noglobe::{Admin, CreateBucketRequest, Error};

async fn make(admin: &Admin) -> Result<(), Error> {
    let photos = CreateBucketRequest { name: "photos".into(), versioning: Some(true), ..Default::default() };
    match admin.create_bucket(&photos).await {
        Ok(()) => println!("made"),
        // The same program ran before.
        Err(error) if error.code() == Some("BucketAlreadyOwnedByYou") => println!("there already"),
        Err(error) => return Err(error),
    }
    Ok(())
}
```

`versioning` keeps older versions of replaced and deleted files, `encryption` encrypts new files on
disk, `object_lock` makes it possible to lock files against deletion.
In `set_bucket_object_lock`, `default: None` means object lock without a default retention: only files
that are locked one by one are protected.

### Give an application access to one bucket

In the console this is **Connect an application**. From a program: a policy, a user without a
password that has it, and a key for this user.

```rust
use noglobe::{Admin, CreateAccessKeyRequest, CreateUserRequest, Error, SetPolicyRequest};

const POLICY: &str = r#"{
  "Version": "2012-10-17",
  "Statement": [
    { "Effect": "Allow", "Action": ["s3:PutObject", "s3:GetObject"], "Resource": "arn:aws:s3:::statements/*" },
    { "Effect": "Allow", "Action": "s3:ListBucket", "Resource": "arn:aws:s3:::statements" }
  ]
}"#;

async fn connect(admin: &Admin) -> Result<(), Error> {
    let policy = SetPolicyRequest { name: "statements-app".into(), document: POLICY.into() };
    admin.set_policy(&policy).await?;

    let user = CreateUserRequest {
        name: "statement-mailer".into(),
        policies: Some(vec!["statements-app".into()]),
        ..Default::default()
    };
    admin.create_user(&user).await?;

    let options = CreateAccessKeyRequest {
        description: Some("statement mailer".into()),
        expires_in_days: Some(365),
        ..Default::default()
    };
    let key = admin.create_access_key("statement-mailer", &options).await?;
    // The secret key comes only now. Put it where the application finds it, not into a log.
    println!("{} and a secret key of {} characters", key.access_key_id, key.secret_key.len());
    Ok(())
}
```

`set_policy` makes a policy or changes it. The other two calls fail if the user exists already.
`{:?}` on `key` shows `***` instead of the secret key.

### Ask whether somebody may do something

```rust
use noglobe::{Admin, CreateUserRequest, Error, SimulatePolicyRequest};

async fn ask(admin: &Admin) -> Result<(), Error> {
    let user = CreateUserRequest {
        name: "reader".into(),
        policies: Some(vec!["ReadOnly".into()]),
        ..Default::default()
    };
    admin.create_user(&user).await?;

    for action in ["s3:GetObject", "s3:DeleteObject"] {
        let question = SimulatePolicyRequest {
            user: "reader".into(),
            action: action.into(),
            resource: "arn:aws:s3:::statements/2026/12/customer-1842.pdf".into(),
            ..Default::default()
        };
        println!("{action}: {}", admin.simulate_policy(&question).await?.allowed);
    }
    Ok(())
}
```

```text
s3:GetObject: true
s3:DeleteObject: false
```

### Delete old files by a rule

If the application knows how long a file is needed, use
[`expires_in`](Files.md#files-that-end) when it uploads. A lifecycle rule is for the rest, for
example for a folder into which others upload:

```rust
use noglobe::{Admin, Error, LifecycleRule, SetBucketLifecycleRequest};

async fn clean_up(admin: &Admin) -> Result<(), Error> {
    let rule = LifecycleRule {
        id: "inbox".into(),
        enabled: true,
        prefix: "inbox/".into(),
        expire_days: Some(7),
        ..Default::default()
    };
    let rules = SetBucketLifecycleRequest { rules: vec![rule] };
    admin.set_bucket_lifecycle("statements", &rules).await?;
    println!("{:?}", admin.get_bucket_lifecycle("statements").await?.rules[0].expire_days);
    Ok(())
}
```

A call that begins with `set_` replaces the whole setting. To add a rule, read the rules, add yours
and send all of them.

### Delete a folder

```rust
use noglobe::{Admin, DeleteObjectsRequest, Error};

async fn delete(admin: &Admin) -> Result<(), Error> {
    let folder = DeleteObjectsRequest { prefix: Some("2025/".into()), ..Default::default() };
    loop {
        let answer = admin.delete_objects("statements", &folder).await?;
        println!("{} deleted", answer.deleted);
        if !answer.more {
            return Ok(());
        }
    }
}
```

The prefix ends in `/`. Instead of it, `keys` takes up to 1000 keys. A bucket must be empty before
`delete_bucket` removes it.

### Switch a key off

```rust
use noglobe::{Admin, Error, SetAccessKeyStatusRequest};

async fn switch_off(admin: &Admin) -> Result<(), Error> {
    for key in admin.list_access_keys().await?.keys {
        if key.description == "statement mailer" {
            let inactive = SetAccessKeyStatusRequest { status: "inactive".into() };
            admin.set_access_key_status(&key.access_key_id, &inactive).await?;
            println!("{} is off", key.access_key_id);
        }
    }
    Ok(())
}
```

All links made with this key stop at the same moment. `active` switches it on again.

## All calls

`Request` types have the arguments that are not in the path; their fields are on
[docs.rs](https://docs.rs/noglobe-client). `Value` is `serde_json::Value`: the answer as JSON.

### Buckets

| Method | Answer | |
|---|---|---|
| `list_buckets()` | `ListBucketsResult` | List buckets |
| `create_bucket(&CreateBucketRequest)` |  | Create a bucket |
| `get_bucket(bucket)` | `Value` | Usage and settings of a bucket |
| `delete_bucket(bucket)` |  | Delete an empty bucket |
| `get_bucket_policy(bucket)` | `GetBucketPolicyResult` | Read the bucket policy |
| `set_bucket_policy(bucket, &SetBucketPolicyRequest)` |  | Replace the bucket policy |
| `delete_bucket_policy(bucket)` |  | Remove the bucket policy |
| `set_bucket_versioning(bucket, &SetBucketVersioningRequest)` |  | Turn versioning on or suspend it |
| `set_bucket_encryption(bucket, &SetBucketEncryptionRequest)` |  | Encrypt new objects on disk |
| `set_bucket_object_lock(bucket, &SetBucketObjectLockRequest)` |  | Turn object lock on, or change the default retention |
| `get_bucket_lifecycle(bucket)` | `GetBucketLifecycleResult` | Read the lifecycle rules |
| `set_bucket_lifecycle(bucket, &SetBucketLifecycleRequest)` |  | Replace the lifecycle rules; an empty list removes them |
| `set_bucket_tags(bucket, &SetBucketTagsRequest)` |  | Replace the tags of a bucket |
| `set_bucket_cors(bucket, &SetBucketCorsRequest)` |  | Replace the rules for web pages of other origins; an empty list removes them |

### What is in a bucket

| Method | Answer | |
|---|---|---|
| `set_object_tags(bucket, &SetObjectTagsRequest)` |  | Replace the tags of an object |
| `list_object_versions(bucket, &ListObjectVersionsRequest)` | `ListObjectVersionsResult` | Versions of one object, newest first |
| `change_object_version(bucket, &ChangeObjectVersionRequest)` |  | Make a version the current one, or delete it for good |
| `list_deleted_objects(bucket, &ListDeletedObjectsRequest)` | `ListDeletedObjectsResult` | Deleted files that can be brought back, in a bucket with versions |
| `restore_deleted_object(bucket, &RestoreDeletedObjectRequest)` |  | Bring a deleted file back, by the id from `list_deleted_objects` |
| `delete_objects(bucket, &DeleteObjectsRequest)` | `DeleteObjectsResult` | Delete up to 1000 keys, or a folder; repeat it while `more` is true |
| `list_unfinished_uploads(bucket)` | `Value` | Uploads in parts, by S3 tools, that were not finished |
| `abort_upload(bucket, &AbortUploadRequest)` |  | Remove such an upload |

### Public files and stored links

| Method | Answer | |
|---|---|---|
| `get_sharing(bucket, &GetSharingRequest)` | `GetSharingResult` | What people without an account can read |
| `set_public_access(bucket, &SetPublicAccessRequest)` | `SetPublicAccessResult` | Make a file, a folder or the bucket readable for everybody, or private again |
| `create_share_link(bucket, &CreateShareLinkRequest)` | `Link` | Make a link that the server remembers; it can be ended alone |
| `delete_share_link(bucket, &DeleteShareLinkRequest)` |  | End such a link |

### Notifications and replication

| Method | Answer | |
|---|---|---|
| `get_bucket_notifications(bucket)` | `GetBucketNotificationsResult` | Read the notification rules and what waits to be sent |
| `set_bucket_notifications(bucket, &SetBucketNotificationsRequest)` |  | Replace the notification rules; the field queue is ignored |
| `get_bucket_replication(bucket)` | `GetBucketReplicationResult` | Read the replication rules and what waits to be sent |
| `set_bucket_replication(bucket, &SetBucketReplicationRequest)` |  | Replace the replication rules; the field queue is ignored |
| `sync_bucket_replication(bucket, &SyncBucketReplicationRequest)` |  | Copy all objects again that the other side does not have |
| `list_targets()` | `ListTargetsResult` | List web hooks and S3 servers |
| `create_target(&CreateTargetRequest)` |  | Add a web hook or an S3 server |
| `update_target(target, &UpdateTargetRequest)` |  | Change a target |
| `delete_target(target)` |  | Remove a target that no bucket uses |
| `test_target(target)` | `TestTargetResult` | Try to reach a target with its credentials |

### Users

| Method | Answer | |
|---|---|---|
| `list_users()` | `ListUsersResult` | List users |
| `create_user(&CreateUserRequest)` |  | Create a user |
| `get_user(user)` | `UserDetail` | Details of a user |
| `delete_user(user)` |  | Delete a user |
| `set_user_status(user, &SetUserStatusRequest)` |  | Enable or disable a user |
| `set_user_password(user, &SetUserPasswordRequest)` |  | Set a user's password |
| `reset_user_mfa(user)` |  | Remove a user's second factor |
| `attach_user_policy(user, &AttachUserPolicyRequest)` |  | Give a policy to a user |
| `detach_user_policy(user, policy)` |  | Take it away |
| `list_user_sessions(user)` | `Value` | Open sessions of a user |
| `delete_session(session_id)` |  | End a session |
| `list_sessions()` | `Value` | Every open session |

### Access keys

| Method | Answer | |
|---|---|---|
| `list_user_access_keys(user)` | `ListUserAccessKeysResult` | List a user's access keys |
| `create_access_key(user, &CreateAccessKeyRequest)` | `NewAccessKey` | Create an access key; the answer has the secret key, only once |
| `set_access_key_status(key_id, &SetAccessKeyStatusRequest)` |  | Enable or disable a key |
| `delete_access_key(key_id)` |  | Delete a key |
| `list_access_keys()` | `ListAccessKeysResult` | Every access key |

### Groups

| Method | Answer | |
|---|---|---|
| `list_groups()` | `ListGroupsResult` | List groups |
| `create_group(&CreateGroupRequest)` |  | Create a group |
| `get_group(group)` | `Group` | Details of a group |
| `delete_group(group)` |  | Delete a group |
| `add_group_member(group, &AddGroupMemberRequest)` |  | Add a user to a group |
| `remove_group_member(group, user)` |  | Remove a user from a group |
| `attach_group_policy(group, &AttachGroupPolicyRequest)` |  | Give a policy to a group |
| `detach_group_policy(group, policy)` |  | Take it away |

### Policies

| Method | Answer | |
|---|---|---|
| `list_policies()` | `Value` | List policies |
| `set_policy(&SetPolicyRequest)` |  | Create or change a policy |
| `get_policy(policy)` | `Value` | A policy with its versions |
| `delete_policy(policy)` |  | Delete a policy |
| `validate_policy(&ValidatePolicyRequest)` | `ValidatePolicyResult` | Check a document without saving |
| `get_policy_catalogue()` | `Value` | Known actions, conditions and operators |
| `simulate_policy(&SimulatePolicyRequest)` | `SimulatePolicyResult` | Would this request be allowed? |

### Single sign-on

| Method | Answer | |
|---|---|---|
| `list_identity_providers()` | `Value` | List providers |
| `create_identity_provider(&CreateIdentityProviderRequest)` |  | Add a provider |
| `get_identity_provider(provider)` | `Provider` | A provider |
| `update_identity_provider(provider, &UpdateIdentityProviderRequest)` |  | Change a provider |
| `delete_identity_provider(provider)` |  | Remove a provider |
| `test_identity_provider(&TestIdentityProviderRequest)` |  | Read a provider's configuration |

### Servers

| Method | Answer | |
|---|---|---|
| `get_security_overview()` | `Value` | Findings of the security center |
| `get_system_info()` | `Value` | Version and disks of this node |
| `get_cluster()` | `Cluster` | Nodes, disks and repairs |
| `declare_disk_lost(&DeclareDiskLostRequest)` |  | Declare a missing disk lost |
| `remove_node(node)` |  | Remove a stopped node |
| `start_disk_check()` |  | Check all stored data now |
| `set_rebalancing(&SetRebalancingRequest)` |  | Start or stop moving data to disks and nodes that were added |

## Everything else: request

`request` calls any address of the management API, also one that is newer than this library:

```rust
use noglobe::{Admin, Error, Method};

async fn show(admin: &Admin) -> Result<(), Error> {
    let answer = admin.request(Method::GET, "/buckets", &[], None).await?;
    println!("{}", answer["buckets"][0]["name"]);

    let query = [("key", "2026/12/customer-1842.pdf")];
    let answer = admin.request(Method::GET, "/buckets/statements/versions", &query, None).await?;
    println!("{}", answer["versions"]);
    Ok(())
}
```

- The path is the part after `/_noglobe/v1`. Names in it must be percent-encoded: `ü` is `%C3%BC`.
- The query is a list of pairs, not encoded.
- The body is a `serde_json::Value`, for example `Some(&json!({ "name": "photos" }))`; that needs
  `cargo add serde_json`.
- The answer is a `serde_json::Value`, `Null` if there is no content.

[The management API](https://noglobe.io/docs/console-api.html) and
[all of its calls](https://noglobe.io/docs/api-reference.html) are described with the server.

## Errors

They are the same as for files, see [Errors and retries](Errors-and-retries.md). Only calls that
read (`list_…`, `get_…`) are repeated after a broken connection. After an `Error::Connection` from
another call, look whether it was done before you repeat it.
