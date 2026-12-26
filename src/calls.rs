// Written by clients/generate.mjs from docs/api/openapi.json.
//! Types and calls of the API.

use std::collections::BTreeMap;

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::{Client, Error, path};

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Session {
    /// One of ok, mfa_required, mfa_enrollment_required
    pub status: String,
    pub user: String,
    pub csrf_token: String,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AccessKey {
    pub access_key_id: String,
    pub owner: String,
    /// One of active, inactive
    pub status: String,
    /// Unix seconds
    pub created_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
    pub service_account: bool,
    pub description: String,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NewAccessKey {
    pub access_key_id: String,
    pub owner: String,
    /// One of active, inactive
    pub status: String,
    /// Unix seconds
    pub created_at: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<i64>,
    pub service_account: bool,
    pub description: String,
    /// Returned only here
    pub secret_key: String,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct User {
    pub name: String,
    pub is_root: bool,
    /// One of active, disabled
    pub status: String,
    /// Unix seconds
    pub created_at: i64,
    pub mfa_enabled: bool,
    pub groups: Vec<String>,
    pub policies: Vec<String>,
    pub locked: bool,
    pub password_set: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    /// Unix seconds
    pub created_at: i64,
    pub members: Vec<String>,
    pub policies: Vec<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Bucket {
    pub name: String,
    /// Unix seconds
    pub created_at: i64,
    pub objects: i64,
    pub bytes: i64,
    pub has_policy: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LifecycleRule {
    pub id: String,
    pub enabled: bool,
    pub prefix: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub larger_than: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smaller_than: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expire_days: Option<i64>,
    /// Unix seconds, midnight UTC
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expire_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expire_markers: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noncurrent_days: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noncurrent_keep: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abort_days: Option<i64>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ObjectVersion {
    pub id: String,
    pub latest: bool,
    pub marker: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etag: Option<String>,
    /// Unix seconds
    pub modified: i64,
    pub legal_hold: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retention: Option<ObjectVersionRetention>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ObjectVersionRetention {
    /// One of GOVERNANCE, COMPLIANCE
    pub mode: String,
    /// Unix seconds
    pub until: i64,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Provider {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub display_name: String,
    pub enabled: bool,
    pub issuer: String,
    pub client_id: String,
    /// Write only; leave out to keep it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    pub scopes: Vec<String>,
    pub username_claim: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups_claim: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_mappings: Option<BTreeMap<String, Vec<String>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_groups: Option<Vec<String>>,
    /// Create an account at the first sign-in
    pub create_users: bool,
    /// Only when changing a provider
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove_client_secret: Option<bool>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Cluster {
    /// One of standalone, distributed
    pub mode: String,
    pub node: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leader: Option<i64>,
    pub voters: ClusterVoters,
    pub nodes: Vec<ClusterNode>,
    pub disks: Vec<ClusterDisk>,
    pub repair: ClusterRepair,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterVoters {
    pub total: i64,
    pub online: i64,
    pub needed: i64,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterNode {
    pub id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
    /// One of leader, follower, joining, not a member
    pub role: String,
    pub online: bool,
    pub this: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterDisk {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub node: Option<i64>,
    /// One of online, missing, lost
    pub status: String,
    pub in_use: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterRepair {
    pub queued: i64,
    pub more: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StartMfaEnrollmentResult {
    pub secret: String,
    pub otpauth_uri: String,
    pub enrollment_token: String,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FinishMfaEnrollmentResult {
    pub status: String,
    pub recovery_codes: Vec<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListBucketsResult {
    pub buckets: Vec<Bucket>,
    pub can_create: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetBucketPolicyResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub document: Option<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SetBucketObjectLockDefault {
    /// One of GOVERNANCE, COMPLIANCE
    pub mode: String,
    pub period: i64,
    pub years: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetBucketLifecycleResult {
    pub rules: Vec<LifecycleRule>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListObjectVersionsResult {
    pub versions: Vec<ObjectVersion>,
    pub more: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListDeletedObjectsResult {
    pub entries: Vec<ListDeletedObjectsResultEntry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListDeletedObjectsResultEntry {
    pub key: String,
    pub id: String,
    /// Unix seconds
    pub deleted_at: i64,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PutObjectResult {
    pub etag: String,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListUsersResult {
    pub users: Vec<User>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListUserKeysResult {
    pub access_keys: Vec<AccessKey>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListGroupsResult {
    pub groups: Vec<Group>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CheckPolicyResult {
    pub valid: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SimulateResult {
    pub allowed: bool,
    pub reason: String,
    pub matched: Vec<serde_json::Value>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListAllKeysResult {
    pub keys: Vec<AccessKey>,
}

/// Arguments of [`Client::start_mfa_enrollment`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct StartMfaEnrollmentRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub current_password: Option<String>,
}

/// Arguments of [`Client::finish_mfa_enrollment`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct FinishMfaEnrollmentRequest {
    pub enrollment_token: String,
    pub code: String,
}

/// Arguments of [`Client::change_password`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

/// Arguments of [`Client::create_bucket`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateBucketRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub versioning: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub object_lock: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encryption: Option<bool>,
}

/// Arguments of [`Client::put_bucket_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct PutBucketPolicyRequest {
    /// The JSON policy document as a string
    pub document: String,
}

/// Arguments of [`Client::set_bucket_versioning`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketVersioningRequest {
    pub enabled: bool,
}

/// Arguments of [`Client::set_bucket_encryption`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketEncryptionRequest {
    pub enabled: bool,
}

/// Arguments of [`Client::set_bucket_object_lock`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketObjectLockRequest {
    pub default: SetBucketObjectLockDefault,
}

/// Arguments of [`Client::put_bucket_lifecycle`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct PutBucketLifecycleRequest {
    pub rules: Vec<LifecycleRule>,
}

/// Arguments of [`Client::list_object_versions`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListObjectVersionsRequest {
    #[serde(skip)]
    pub key: String,
}

/// Arguments of [`Client::change_object_version`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ChangeObjectVersionRequest {
    pub key: String,
    pub id: String,
    pub action: String,
}

/// Arguments of [`Client::list_deleted_objects`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListDeletedObjectsRequest {
    #[serde(skip)]
    pub prefix: Option<String>,
    #[serde(skip)]
    pub after: Option<String>,
}

/// Arguments of [`Client::undelete_object`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct UndeleteObjectRequest {
    pub key: String,
    /// Id of the delete marker
    pub id: String,
}

/// Arguments of [`Client::list_objects`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListObjectsRequest {
    #[serde(skip)]
    pub prefix: Option<String>,
    #[serde(skip)]
    pub after: Option<String>,
}

/// Arguments of [`Client::get_object_details`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetObjectDetailsRequest {
    #[serde(skip)]
    pub key: String,
}

/// Arguments of [`Client::put_object`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct PutObjectRequest {
    #[serde(skip)]
    pub key: String,
    #[serde(skip)]
    pub overwrite: Option<bool>,
}

/// Arguments of [`Client::get_object`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetObjectRequest {
    #[serde(skip)]
    pub key: String,
    #[serde(skip)]
    pub version: Option<String>,
}

/// Arguments of [`Client::delete_objects`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeleteObjectsRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

/// Arguments of [`Client::abort_upload`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AbortUploadRequest {
    #[serde(skip)]
    pub key: String,
    #[serde(skip)]
    pub id: String,
}

/// Arguments of [`Client::create_user`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateUserRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policies: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<String>>,
}

/// Arguments of [`Client::set_user_status`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetUserStatusRequest {
    pub status: String,
}

/// Arguments of [`Client::set_user_password`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetUserPasswordRequest {
    pub password: String,
}

/// Arguments of [`Client::attach_user_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AttachUserPolicyRequest {
    pub policy: String,
}

/// Arguments of [`Client::create_key`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateKeyRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
}

/// Arguments of [`Client::set_key_status`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetKeyStatusRequest {
    pub status: String,
}

/// Arguments of [`Client::create_group`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateGroupRequest {
    pub name: String,
}

/// Arguments of [`Client::add_group_member`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AddGroupMemberRequest {
    pub user: String,
}

/// Arguments of [`Client::attach_group_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AttachGroupPolicyRequest {
    pub policy: String,
}

/// Arguments of [`Client::put_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct PutPolicyRequest {
    pub name: String,
    /// The JSON policy document as a string
    pub document: String,
}

/// Arguments of [`Client::check_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CheckPolicyRequest {
    /// The JSON policy document as a string
    pub document: String,
}

/// Arguments of [`Client::simulate`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SimulateRequest {
    pub user: String,
    pub action: String,
    pub resource: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<BTreeMap<String, Vec<String>>>,
}

/// Arguments of [`Client::create_identity_provider`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateIdentityProviderRequest {
    pub display_name: String,
    pub enabled: bool,
    pub issuer: String,
    pub client_id: String,
    pub scopes: Vec<String>,
    pub username_claim: String,
    /// Create an account at the first sign-in
    pub create_users: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Write only; leave out to keep it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups_claim: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_mappings: Option<BTreeMap<String, Vec<String>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_groups: Option<Vec<String>>,
    /// Only when changing a provider
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove_client_secret: Option<bool>,
}

/// Arguments of [`Client::put_identity_provider`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct PutIdentityProviderRequest {
    pub display_name: String,
    pub enabled: bool,
    pub issuer: String,
    pub client_id: String,
    pub scopes: Vec<String>,
    pub username_claim: String,
    /// Create an account at the first sign-in
    pub create_users: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Write only; leave out to keep it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_secret: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups_claim: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_mappings: Option<BTreeMap<String, Vec<String>>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default_groups: Option<Vec<String>>,
    /// Only when changing a provider
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remove_client_secret: Option<bool>,
}

/// Arguments of [`Client::test_identity_provider`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct TestIdentityProviderRequest {
    pub issuer: String,
}

/// Arguments of [`Client::declare_disk_lost`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeclareDiskLostRequest {
    pub disk_id: String,
}

impl Client {
    /// Begin two-factor enrollment.
    pub async fn start_mfa_enrollment(&self, req: &StartMfaEnrollmentRequest) -> Result<StartMfaEnrollmentResult, Error> {
        self.call(Method::POST, "/auth/mfa/enroll/start", &[], Some(req)).await
    }

    /// Confirm two-factor enrollment.
    pub async fn finish_mfa_enrollment(&self, req: &FinishMfaEnrollmentRequest) -> Result<FinishMfaEnrollmentResult, Error> {
        self.call(Method::POST, "/auth/mfa/enroll/finish", &[], Some(req)).await
    }

    /// Who is signed in.
    pub async fn get_session(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/auth/session", &[], None::<&()>).await
    }

    /// Change your password.
    pub async fn change_password(&self, req: &ChangePasswordRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/auth/password", &[], Some(req)).await
    }

    /// Providers offered on the sign-in page.
    pub async fn list_sign_in_providers(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/auth/providers", &[], None::<&()>).await
    }

    /// List buckets.
    pub async fn list_buckets(&self) -> Result<ListBucketsResult, Error> {
        self.call(Method::GET, "/buckets", &[], None::<&()>).await
    }

    /// Create a bucket.
    pub async fn create_bucket(&self, req: &CreateBucketRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/buckets", &[], Some(req)).await
    }

    /// Details of a bucket.
    pub async fn get_bucket(&self, bucket: &str) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}", &[bucket]), &[], None::<&()>).await
    }

    /// Delete an empty bucket.
    pub async fn delete_bucket(&self, bucket: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/buckets/{bucket}", &[bucket]), &[], None::<&()>).await
    }

    /// Read the bucket policy.
    pub async fn get_bucket_policy(&self, bucket: &str) -> Result<GetBucketPolicyResult, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/policy", &[bucket]), &[], None::<&()>).await
    }

    /// Replace the bucket policy.
    pub async fn put_bucket_policy(&self, bucket: &str, req: &PutBucketPolicyRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/policy", &[bucket]), &[], Some(req)).await
    }

    /// Remove the bucket policy.
    pub async fn delete_bucket_policy(&self, bucket: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/buckets/{bucket}/policy", &[bucket]), &[], None::<&()>).await
    }

    /// Turn versioning on or suspend it.
    pub async fn set_bucket_versioning(&self, bucket: &str, req: &SetBucketVersioningRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/versioning", &[bucket]), &[], Some(req)).await
    }

    /// Encrypt new objects on disk.
    pub async fn set_bucket_encryption(&self, bucket: &str, req: &SetBucketEncryptionRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/encryption", &[bucket]), &[], Some(req)).await
    }

    /// Turn object lock on, or change the default retention.
    pub async fn set_bucket_object_lock(&self, bucket: &str, req: &SetBucketObjectLockRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/object-lock", &[bucket]), &[], Some(req)).await
    }

    /// Read the lifecycle rules.
    pub async fn get_bucket_lifecycle(&self, bucket: &str) -> Result<GetBucketLifecycleResult, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/lifecycle", &[bucket]), &[], None::<&()>).await
    }

    /// Replace the lifecycle rules; an empty list removes them.
    pub async fn put_bucket_lifecycle(&self, bucket: &str, req: &PutBucketLifecycleRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/lifecycle", &[bucket]), &[], Some(req)).await
    }

    /// Versions of one object, newest first.
    pub async fn list_object_versions(&self, bucket: &str, req: &ListObjectVersionsRequest) -> Result<ListObjectVersionsResult, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/versions", &[bucket]), &[("key", Some(req.key.to_string()))], None::<&()>).await
    }

    /// Make a version the current one, or delete it for good.
    pub async fn change_object_version(&self, bucket: &str, req: &ChangeObjectVersionRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/buckets/{bucket}/versions", &[bucket]), &[], Some(req)).await
    }

    /// Objects hidden by a delete marker.
    pub async fn list_deleted_objects(&self, bucket: &str, req: &ListDeletedObjectsRequest) -> Result<ListDeletedObjectsResult, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/deleted", &[bucket]), &[("prefix", req.prefix.as_ref().map(ToString::to_string)), ("after", req.after.as_ref().map(ToString::to_string))], None::<&()>).await
    }

    /// Bring a deleted object back.
    pub async fn undelete_object(&self, bucket: &str, req: &UndeleteObjectRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/buckets/{bucket}/undelete", &[bucket]), &[], Some(req)).await
    }

    /// List one folder level.
    pub async fn list_objects(&self, bucket: &str, req: &ListObjectsRequest) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/objects", &[bucket]), &[("prefix", req.prefix.as_ref().map(ToString::to_string)), ("after", req.after.as_ref().map(ToString::to_string))], None::<&()>).await
    }

    /// Details of an object.
    pub async fn get_object_details(&self, bucket: &str, req: &GetObjectDetailsRequest) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/object", &[bucket]), &[("key", Some(req.key.to_string()))], None::<&()>).await
    }

    /// Upload an object (the body is its content).
    pub async fn put_object(&self, bucket: &str, req: &PutObjectRequest, data: impl Into<reqwest::Body>) -> Result<PutObjectResult, Error> {
        self.upload(Method::PUT, &path("/buckets/{bucket}/object", &[bucket]), &[("key", Some(req.key.to_string())), ("overwrite", req.overwrite.as_ref().map(ToString::to_string))], data.into()).await
    }

    /// Download an object.
    pub async fn get_object(&self, bucket: &str, req: &GetObjectRequest) -> Result<reqwest::Response, Error> {
        self.stream(Method::GET, &path("/buckets/{bucket}/download", &[bucket]), &[("key", Some(req.key.to_string())), ("version", req.version.as_ref().map(ToString::to_string))]).await
    }

    /// Delete keys or a whole prefix, up to 500 objects per call.
    pub async fn delete_objects(&self, bucket: &str, req: &DeleteObjectsRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/buckets/{bucket}/delete", &[bucket]), &[], Some(req)).await
    }

    /// Unfinished multipart uploads.
    pub async fn list_uploads(&self, bucket: &str) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/uploads", &[bucket]), &[], None::<&()>).await
    }

    /// Abort a multipart upload.
    pub async fn abort_upload(&self, bucket: &str, req: &AbortUploadRequest) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/buckets/{bucket}/uploads", &[bucket]), &[("key", Some(req.key.to_string())), ("id", Some(req.id.to_string()))], None::<&()>).await
    }

    /// List users.
    pub async fn list_users(&self) -> Result<ListUsersResult, Error> {
        self.call(Method::GET, "/iam/users", &[], None::<&()>).await
    }

    /// Create a user.
    pub async fn create_user(&self, req: &CreateUserRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/iam/users", &[], Some(req)).await
    }

    /// Details of a user.
    pub async fn get_user(&self, user: &str) -> Result<User, Error> {
        self.call(Method::GET, &path("/iam/users/{name}", &[user]), &[], None::<&()>).await
    }

    /// Delete a user.
    pub async fn delete_user(&self, user: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/users/{name}", &[user]), &[], None::<&()>).await
    }

    /// Enable or disable a user.
    pub async fn set_user_status(&self, user: &str, req: &SetUserStatusRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/iam/users/{name}/status", &[user]), &[], Some(req)).await
    }

    /// Set a user's password.
    pub async fn set_user_password(&self, user: &str, req: &SetUserPasswordRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/iam/users/{name}/password", &[user]), &[], Some(req)).await
    }

    /// Remove a user's second factor.
    pub async fn reset_user_mfa(&self, user: &str) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/iam/users/{name}/mfa/reset", &[user]), &[], None::<&()>).await
    }

    /// Attach a policy.
    pub async fn attach_user_policy(&self, user: &str, req: &AttachUserPolicyRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/iam/users/{name}/policies", &[user]), &[], Some(req)).await
    }

    /// Detach a policy.
    pub async fn detach_user_policy(&self, user: &str, policy: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/users/{name}/policies/{policy}", &[user, policy]), &[], None::<&()>).await
    }

    /// Open sessions of a user.
    pub async fn list_user_sessions(&self, user: &str) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, &path("/iam/users/{name}/sessions", &[user]), &[], None::<&()>).await
    }

    /// End a session.
    pub async fn end_session(&self, session_id: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/sessions/{id}", &[session_id]), &[], None::<&()>).await
    }

    /// List a user's access keys.
    pub async fn list_user_keys(&self, user: &str) -> Result<ListUserKeysResult, Error> {
        self.call(Method::GET, &path("/iam/users/{name}/keys", &[user]), &[], None::<&()>).await
    }

    /// Create an access key or service account.
    pub async fn create_key(&self, user: &str, req: &CreateKeyRequest) -> Result<NewAccessKey, Error> {
        self.call(Method::POST, &path("/iam/users/{name}/keys", &[user]), &[], Some(req)).await
    }

    /// Enable or disable a key.
    pub async fn set_key_status(&self, key_id: &str, req: &SetKeyStatusRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/iam/keys/{id}/status", &[key_id]), &[], Some(req)).await
    }

    /// Delete a key.
    pub async fn delete_key(&self, key_id: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/keys/{id}", &[key_id]), &[], None::<&()>).await
    }

    /// List groups.
    pub async fn list_groups(&self) -> Result<ListGroupsResult, Error> {
        self.call(Method::GET, "/iam/groups", &[], None::<&()>).await
    }

    /// Create a group.
    pub async fn create_group(&self, req: &CreateGroupRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/iam/groups", &[], Some(req)).await
    }

    /// Details of a group.
    pub async fn get_group(&self, group: &str) -> Result<Group, Error> {
        self.call(Method::GET, &path("/iam/groups/{name}", &[group]), &[], None::<&()>).await
    }

    /// Delete a group.
    pub async fn delete_group(&self, group: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/groups/{name}", &[group]), &[], None::<&()>).await
    }

    /// Add a member.
    pub async fn add_group_member(&self, group: &str, req: &AddGroupMemberRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/iam/groups/{name}/members", &[group]), &[], Some(req)).await
    }

    /// Remove a member.
    pub async fn remove_group_member(&self, group: &str, user: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/groups/{name}/members/{user}", &[group, user]), &[], None::<&()>).await
    }

    /// Attach a policy.
    pub async fn attach_group_policy(&self, group: &str, req: &AttachGroupPolicyRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/iam/groups/{name}/policies", &[group]), &[], Some(req)).await
    }

    /// Detach a policy.
    pub async fn detach_group_policy(&self, group: &str, policy: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/groups/{name}/policies/{policy}", &[group, policy]), &[], None::<&()>).await
    }

    /// List policies.
    pub async fn list_policies(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/iam/policies", &[], None::<&()>).await
    }

    /// Create or change a policy.
    pub async fn put_policy(&self, req: &PutPolicyRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/iam/policies", &[], Some(req)).await
    }

    /// A policy with its versions.
    pub async fn get_policy(&self, policy: &str) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, &path("/iam/policies/{name}", &[policy]), &[], None::<&()>).await
    }

    /// Delete a policy.
    pub async fn delete_policy(&self, policy: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/policies/{name}", &[policy]), &[], None::<&()>).await
    }

    /// Check a document without saving.
    pub async fn check_policy(&self, req: &CheckPolicyRequest) -> Result<CheckPolicyResult, Error> {
        self.call(Method::POST, "/iam/policy-check", &[], Some(req)).await
    }

    /// Known actions, conditions and operators.
    pub async fn get_policy_catalogue(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/iam/policy-catalogue", &[], None::<&()>).await
    }

    /// Would this request be allowed?.
    pub async fn simulate(&self, req: &SimulateRequest) -> Result<SimulateResult, Error> {
        self.call(Method::POST, "/iam/simulate", &[], Some(req)).await
    }

    /// List providers.
    pub async fn list_identity_providers(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/iam/identity-providers", &[], None::<&()>).await
    }

    /// Add a provider.
    pub async fn create_identity_provider(&self, req: &CreateIdentityProviderRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/iam/identity-providers", &[], Some(req)).await
    }

    /// A provider.
    pub async fn get_identity_provider(&self, provider: &str) -> Result<Provider, Error> {
        self.call(Method::GET, &path("/iam/identity-providers/{id}", &[provider]), &[], None::<&()>).await
    }

    /// Change a provider.
    pub async fn put_identity_provider(&self, provider: &str, req: &PutIdentityProviderRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/iam/identity-providers/{id}", &[provider]), &[], Some(req)).await
    }

    /// Remove a provider.
    pub async fn delete_identity_provider(&self, provider: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/identity-providers/{id}", &[provider]), &[], None::<&()>).await
    }

    /// Read a provider's configuration.
    pub async fn test_identity_provider(&self, req: &TestIdentityProviderRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/iam/identity-provider-test", &[], Some(req)).await
    }

    /// Findings for the security center.
    pub async fn get_security_overview(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/security/overview", &[], None::<&()>).await
    }

    /// Every access key.
    pub async fn list_all_keys(&self) -> Result<ListAllKeysResult, Error> {
        self.call(Method::GET, "/security/keys", &[], None::<&()>).await
    }

    /// Every open session.
    pub async fn list_all_sessions(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/security/sessions", &[], None::<&()>).await
    }

    /// Version and disks of this node.
    pub async fn get_system_info(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/system/info", &[], None::<&()>).await
    }

    /// Nodes, disks and repairs.
    pub async fn get_cluster(&self) -> Result<Cluster, Error> {
        self.call(Method::GET, "/cluster", &[], None::<&()>).await
    }

    /// Declare a missing disk lost.
    pub async fn declare_disk_lost(&self, req: &DeclareDiskLostRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/cluster/lost-disks", &[], Some(req)).await
    }

    /// Remove a stopped node.
    pub async fn remove_node(&self, node: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/cluster/nodes/{id}", &[node]), &[], None::<&()>).await
    }
}
