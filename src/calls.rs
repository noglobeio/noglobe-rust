// Written by clients/generate.mjs from docs/api/openapi.json.
//! Types and calls of the API.

use std::collections::BTreeMap;

use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::{Admin, Error, path};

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
#[derive(Clone, Default, Serialize, Deserialize)]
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

impl std::fmt::Debug for NewAccessKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NewAccessKey")
            .field("access_key_id", &self.access_key_id)
            .field("owner", &self.owner)
            .field("status", &self.status)
            .field("created_at", &self.created_at)
            .field("expires_at", &self.expires_at)
            .field("service_account", &self.service_account)
            .field("description", &self.description)
            .field("secret_key", &"***")
            .finish()
    }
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
pub struct UserDetail {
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
    pub is_self: bool,
    /// False if this user has administrative rights that the caller lacks
    pub can_manage: bool,
    pub session_count: i64,
    pub access_keys: Vec<AccessKey>,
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
    /// Readable without an account: everything, or something in it. One of all, some, 
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub public: Option<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Link {
    pub id: String,
    pub key: String,
    pub by: String,
    /// Unix seconds
    pub created_at: i64,
    /// Unix seconds
    pub expires_at: i64,
    pub download: bool,
    /// Path and query of the link, for its creator and root
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<String>,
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
    /// Only objects with all of these tags
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tags: Option<BTreeMap<String, String>>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CorsRule {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub origins: Vec<String>,
    pub methods: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expose: Option<Vec<String>>,
    /// Seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_age: Option<i64>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Queue {
    /// Events that are not sent yet
    pub waiting: i64,
    /// Events dropped because too many were waiting
    pub lost: i64,
    /// Why the last attempt failed
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Unix seconds
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<i64>,
    /// Existing objects are being copied
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub syncing: Option<bool>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NotificationRule {
    pub id: String,
    /// Name of a web hook
    pub target: String,
    /// Such as s3:ObjectCreated:*
    pub events: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suffix: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<Queue>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReplicationRule {
    pub id: String,
    pub enabled: bool,
    /// Name of an S3 server
    pub target: String,
    /// Bucket on that server
    pub bucket: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
    /// Also delete there what is deleted here
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deletes: Option<bool>,
    /// Copy the objects that exist already
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub queue: Option<Queue>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Target {
    pub name: String,
    /// One of webhook, s3
    pub kind: String,
    pub url: String,
    pub region: String,
    pub access_key: String,
    pub has_secret: bool,
    /// Certificate authority in PEM format; empty: the public ones
    pub ca: String,
    /// Buckets that use it
    pub buckets: Vec<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiskCheck {
    /// Unix seconds; null: requested, not begun
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<i64>,
    /// Unix seconds; null: running
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<i64>,
    pub chunks: i64,
    pub bytes: i64,
    /// Bad copies that are replaced from good ones
    pub replaced: i64,
    /// Bad copies without a good one
    pub lost: i64,
    pub lost_objects: Vec<String>,
    /// Why the check ended early
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped: Option<String>,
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
#[derive(Clone, Default, Serialize, Deserialize)]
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

impl std::fmt::Debug for Provider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Provider")
            .field("id", &self.id)
            .field("display_name", &self.display_name)
            .field("enabled", &self.enabled)
            .field("issuer", &self.issuer)
            .field("client_id", &self.client_id)
            .field("client_secret", &"***")
            .field("scopes", &self.scopes)
            .field("username_claim", &self.username_claim)
            .field("groups_claim", &self.groups_claim)
            .field("group_mappings", &self.group_mappings)
            .field("default_groups", &self.default_groups)
            .field("create_users", &self.create_users)
            .field("remove_client_secret", &self.remove_client_secret)
            .finish()
    }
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
    pub scrub: ClusterScrub,
    pub rebalance: ClusterRebalance,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_bytes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_bytes: Option<i64>,
    /// False if too little space is left for new data
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accepts_data: Option<bool>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterRepair {
    pub queued: i64,
    pub more: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterScrub {
    /// Every disk is checked so often; 0: never
    pub days: i64,
    /// By disk id
    pub disks: BTreeMap<String, DiskCheck>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClusterRebalance {
    pub running: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finished_at: Option<i64>,
    pub checked: i64,
    pub moved: i64,
    pub bytes: i64,
    pub failed: i64,
    /// Why it does not go on at the moment
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<String>,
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
pub struct GetBucketNotificationsResult {
    pub rules: Vec<NotificationRule>,
    pub targets: Vec<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetBucketReplicationResult {
    pub rules: Vec<ReplicationRule>,
    pub targets: Vec<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListTargetsResult {
    pub targets: Vec<Target>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TestTargetResult {
    pub ok: bool,
    pub message: String,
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
pub struct GetSharingResult {
    pub enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base: Option<String>,
    pub public: Vec<GetSharingResultPublic>,
    pub links: Vec<Link>,
    pub can_publish_all: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GetSharingResultPublic {
    pub path: String,
    pub address: String,
    pub by: String,
    /// Unix seconds
    pub at: i64,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SetPublicAccessResult {
    pub address: String,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeleteObjectsResult {
    pub deleted: i64,
    pub more: bool,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListUsersResult {
    pub users: Vec<User>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListUserAccessKeysResult {
    pub access_keys: Vec<AccessKey>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListGroupsResult {
    pub groups: Vec<Group>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ValidatePolicyResult {
    pub valid: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SimulatePolicyResult {
    pub allowed: bool,
    pub reason: String,
    pub matched: Vec<serde_json::Value>,
}

/// Part of an answer or a request.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ListAccessKeysResult {
    pub keys: Vec<AccessKey>,
}

/// Arguments of [`Admin::create_bucket`].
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

/// Arguments of [`Admin::set_bucket_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketPolicyRequest {
    /// The JSON policy document as a string
    pub document: String,
}

/// Arguments of [`Admin::set_bucket_versioning`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketVersioningRequest {
    pub enabled: bool,
}

/// Arguments of [`Admin::set_bucket_encryption`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketEncryptionRequest {
    pub enabled: bool,
}

/// Arguments of [`Admin::set_bucket_object_lock`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketObjectLockRequest {
    pub default: Option<SetBucketObjectLockDefault>,
}

/// Arguments of [`Admin::set_bucket_lifecycle`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketLifecycleRequest {
    pub rules: Vec<LifecycleRule>,
}

/// Arguments of [`Admin::set_bucket_tags`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketTagsRequest {
    pub tags: BTreeMap<String, String>,
}

/// Arguments of [`Admin::set_bucket_cors`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketCorsRequest {
    pub rules: Vec<CorsRule>,
}

/// Arguments of [`Admin::set_bucket_notifications`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketNotificationsRequest {
    pub rules: Vec<NotificationRule>,
}

/// Arguments of [`Admin::set_bucket_replication`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetBucketReplicationRequest {
    pub rules: Vec<ReplicationRule>,
}

/// Arguments of [`Admin::sync_bucket_replication`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SyncBucketReplicationRequest {
    /// Id of the rule
    pub id: String,
}

/// Arguments of [`Admin::create_target`].
#[derive(Clone, Default, Serialize)]
pub struct CreateTargetRequest {
    pub name: String,
    pub kind: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_key: Option<String>,
    /// Secret key, or what web hook calls are signed with. Write only; leave out to keep it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ca: Option<String>,
}

impl std::fmt::Debug for CreateTargetRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateTargetRequest")
            .field("name", &self.name)
            .field("kind", &self.kind)
            .field("url", &self.url)
            .field("region", &self.region)
            .field("access_key", &self.access_key)
            .field("secret", &"***")
            .field("ca", &self.ca)
            .finish()
    }
}

/// Arguments of [`Admin::update_target`].
#[derive(Clone, Default, Serialize)]
pub struct UpdateTargetRequest {
    pub kind: String,
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access_key: Option<String>,
    /// Secret key, or what web hook calls are signed with. Write only; leave out to keep it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secret: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ca: Option<String>,
}

impl std::fmt::Debug for UpdateTargetRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateTargetRequest")
            .field("kind", &self.kind)
            .field("url", &self.url)
            .field("region", &self.region)
            .field("access_key", &self.access_key)
            .field("secret", &"***")
            .field("ca", &self.ca)
            .finish()
    }
}

/// Arguments of [`Admin::set_object_tags`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetObjectTagsRequest {
    #[serde(skip)]
    pub key: String,
    pub tags: BTreeMap<String, String>,
}

/// Arguments of [`Admin::list_object_versions`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListObjectVersionsRequest {
    #[serde(skip)]
    pub key: String,
}

/// Arguments of [`Admin::change_object_version`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ChangeObjectVersionRequest {
    pub key: String,
    pub id: String,
    pub action: String,
}

/// Arguments of [`Admin::list_deleted_objects`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ListDeletedObjectsRequest {
    #[serde(skip)]
    pub prefix: Option<String>,
    #[serde(skip)]
    pub after: Option<String>,
}

/// Arguments of [`Admin::restore_deleted_object`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct RestoreDeletedObjectRequest {
    pub key: String,
    /// Id of the delete marker
    pub id: String,
}

/// Arguments of [`Admin::get_sharing`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct GetSharingRequest {
    #[serde(skip)]
    pub key: Option<String>,
}

/// Arguments of [`Admin::set_public_access`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetPublicAccessRequest {
    /// Object key, folder with a / at the end, or empty for the bucket
    pub path: String,
    pub public: bool,
}

/// Arguments of [`Admin::create_share_link`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateShareLinkRequest {
    pub key: String,
    pub seconds: i64,
    pub download: bool,
}

/// Arguments of [`Admin::delete_share_link`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeleteShareLinkRequest {
    #[serde(skip)]
    pub id: String,
}

/// Arguments of [`Admin::delete_objects`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeleteObjectsRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<Vec<String>>,
    /// Folder, ending in /
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prefix: Option<String>,
}

/// Arguments of [`Admin::abort_upload`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AbortUploadRequest {
    #[serde(skip)]
    pub key: String,
    #[serde(skip)]
    pub id: String,
}

/// Arguments of [`Admin::create_user`].
#[derive(Clone, Default, Serialize)]
pub struct CreateUserRequest {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policies: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<Vec<String>>,
}

impl std::fmt::Debug for CreateUserRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateUserRequest")
            .field("name", &self.name)
            .field("password", &"***")
            .field("policies", &self.policies)
            .field("groups", &self.groups)
            .finish()
    }
}

/// Arguments of [`Admin::set_user_status`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetUserStatusRequest {
    pub status: String,
}

/// Arguments of [`Admin::set_user_password`].
#[derive(Clone, Default, Serialize)]
pub struct SetUserPasswordRequest {
    pub password: String,
}

impl std::fmt::Debug for SetUserPasswordRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SetUserPasswordRequest")
            .field("password", &"***")
            .finish()
    }
}

/// Arguments of [`Admin::attach_user_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AttachUserPolicyRequest {
    pub policy: String,
}

/// Arguments of [`Admin::create_access_key`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateAccessKeyRequest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_days: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
}

/// Arguments of [`Admin::set_access_key_status`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetAccessKeyStatusRequest {
    pub status: String,
}

/// Arguments of [`Admin::create_group`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateGroupRequest {
    pub name: String,
}

/// Arguments of [`Admin::add_group_member`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AddGroupMemberRequest {
    pub user: String,
}

/// Arguments of [`Admin::attach_group_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct AttachGroupPolicyRequest {
    pub policy: String,
}

/// Arguments of [`Admin::set_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetPolicyRequest {
    pub name: String,
    /// The JSON policy document as a string
    pub document: String,
}

/// Arguments of [`Admin::validate_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct ValidatePolicyRequest {
    /// The JSON policy document as a string
    pub document: String,
}

/// Arguments of [`Admin::simulate_policy`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SimulatePolicyRequest {
    pub user: String,
    pub action: String,
    pub resource: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<BTreeMap<String, Vec<String>>>,
}

/// Arguments of [`Admin::create_identity_provider`].
#[derive(Clone, Default, Serialize)]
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

impl std::fmt::Debug for CreateIdentityProviderRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CreateIdentityProviderRequest")
            .field("display_name", &self.display_name)
            .field("enabled", &self.enabled)
            .field("issuer", &self.issuer)
            .field("client_id", &self.client_id)
            .field("scopes", &self.scopes)
            .field("username_claim", &self.username_claim)
            .field("create_users", &self.create_users)
            .field("id", &self.id)
            .field("client_secret", &"***")
            .field("groups_claim", &self.groups_claim)
            .field("group_mappings", &self.group_mappings)
            .field("default_groups", &self.default_groups)
            .field("remove_client_secret", &self.remove_client_secret)
            .finish()
    }
}

/// Arguments of [`Admin::update_identity_provider`].
#[derive(Clone, Default, Serialize)]
pub struct UpdateIdentityProviderRequest {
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

impl std::fmt::Debug for UpdateIdentityProviderRequest {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("UpdateIdentityProviderRequest")
            .field("display_name", &self.display_name)
            .field("enabled", &self.enabled)
            .field("issuer", &self.issuer)
            .field("client_id", &self.client_id)
            .field("scopes", &self.scopes)
            .field("username_claim", &self.username_claim)
            .field("create_users", &self.create_users)
            .field("id", &self.id)
            .field("client_secret", &"***")
            .field("groups_claim", &self.groups_claim)
            .field("group_mappings", &self.group_mappings)
            .field("default_groups", &self.default_groups)
            .field("remove_client_secret", &self.remove_client_secret)
            .finish()
    }
}

/// Arguments of [`Admin::test_identity_provider`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct TestIdentityProviderRequest {
    pub issuer: String,
}

/// Arguments of [`Admin::declare_disk_lost`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct DeclareDiskLostRequest {
    pub disk_id: String,
}

/// Arguments of [`Admin::set_rebalancing`].
#[derive(Debug, Clone, Default, Serialize)]
pub struct SetRebalancingRequest {
    pub running: bool,
}

impl Admin {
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
    pub async fn set_bucket_policy(&self, bucket: &str, req: &SetBucketPolicyRequest) -> Result<(), Error> {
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
    pub async fn set_bucket_lifecycle(&self, bucket: &str, req: &SetBucketLifecycleRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/lifecycle", &[bucket]), &[], Some(req)).await
    }

    /// Replace the tags of a bucket.
    pub async fn set_bucket_tags(&self, bucket: &str, req: &SetBucketTagsRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/tags", &[bucket]), &[], Some(req)).await
    }

    /// Replace the rules for web pages of other origins; an empty list removes them.
    pub async fn set_bucket_cors(&self, bucket: &str, req: &SetBucketCorsRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/cors", &[bucket]), &[], Some(req)).await
    }

    /// Read the notification rules and what waits to be sent.
    pub async fn get_bucket_notifications(&self, bucket: &str) -> Result<GetBucketNotificationsResult, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/notifications", &[bucket]), &[], None::<&()>).await
    }

    /// Replace the notification rules; the field queue is ignored.
    pub async fn set_bucket_notifications(&self, bucket: &str, req: &SetBucketNotificationsRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/notifications", &[bucket]), &[], Some(req)).await
    }

    /// Read the replication rules and what waits to be sent.
    pub async fn get_bucket_replication(&self, bucket: &str) -> Result<GetBucketReplicationResult, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/replication", &[bucket]), &[], None::<&()>).await
    }

    /// Replace the replication rules; the field queue is ignored.
    pub async fn set_bucket_replication(&self, bucket: &str, req: &SetBucketReplicationRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/replication", &[bucket]), &[], Some(req)).await
    }

    /// Copy all objects again that the other side does not have.
    pub async fn sync_bucket_replication(&self, bucket: &str, req: &SyncBucketReplicationRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/buckets/{bucket}/replication/sync", &[bucket]), &[], Some(req)).await
    }

    /// List web hooks and S3 servers.
    pub async fn list_targets(&self) -> Result<ListTargetsResult, Error> {
        self.call(Method::GET, "/admin/targets", &[], None::<&()>).await
    }

    /// Add a web hook or an S3 server.
    pub async fn create_target(&self, req: &CreateTargetRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/admin/targets", &[], Some(req)).await
    }

    /// Change a target.
    pub async fn update_target(&self, target: &str, req: &UpdateTargetRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/admin/targets/{name}", &[target]), &[], Some(req)).await
    }

    /// Remove a target that no bucket uses.
    pub async fn delete_target(&self, target: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/admin/targets/{name}", &[target]), &[], None::<&()>).await
    }

    /// Try to reach a target with its credentials.
    pub async fn test_target(&self, target: &str) -> Result<TestTargetResult, Error> {
        self.call(Method::POST, &path("/admin/targets/{name}/test", &[target]), &[], None::<&()>).await
    }

    /// Replace the tags of an object.
    pub async fn set_object_tags(&self, bucket: &str, req: &SetObjectTagsRequest) -> Result<(), Error> {
        self.call_empty(Method::PUT, &path("/buckets/{bucket}/object/tags", &[bucket]), &[("key", Some(req.key.to_string()))], Some(req)).await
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
    pub async fn restore_deleted_object(&self, bucket: &str, req: &RestoreDeletedObjectRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/buckets/{bucket}/undelete", &[bucket]), &[], Some(req)).await
    }

    /// What people without an account can read.
    pub async fn get_sharing(&self, bucket: &str, req: &GetSharingRequest) -> Result<GetSharingResult, Error> {
        self.call(Method::GET, &path("/buckets/{bucket}/sharing", &[bucket]), &[("key", req.key.as_ref().map(ToString::to_string))], None::<&()>).await
    }

    /// Make an object, a folder or the bucket public or private.
    pub async fn set_public_access(&self, bucket: &str, req: &SetPublicAccessRequest) -> Result<SetPublicAccessResult, Error> {
        self.call(Method::PUT, &path("/buckets/{bucket}/sharing/public", &[bucket]), &[], Some(req)).await
    }

    /// Create a link to an object.
    pub async fn create_share_link(&self, bucket: &str, req: &CreateShareLinkRequest) -> Result<Link, Error> {
        self.call(Method::POST, &path("/buckets/{bucket}/sharing/links", &[bucket]), &[], Some(req)).await
    }

    /// End a link.
    pub async fn delete_share_link(&self, bucket: &str, req: &DeleteShareLinkRequest) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/buckets/{bucket}/sharing/links", &[bucket]), &[("id", Some(req.id.to_string()))], None::<&()>).await
    }

    /// Delete up to 1000 keys, or a folder: repeat it while more is true.
    pub async fn delete_objects(&self, bucket: &str, req: &DeleteObjectsRequest) -> Result<DeleteObjectsResult, Error> {
        self.call(Method::POST, &path("/buckets/{bucket}/delete", &[bucket]), &[], Some(req)).await
    }

    /// Unfinished multipart uploads.
    pub async fn list_unfinished_uploads(&self, bucket: &str) -> Result<serde_json::Value, Error> {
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
    pub async fn get_user(&self, user: &str) -> Result<UserDetail, Error> {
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
    pub async fn delete_session(&self, session_id: &str) -> Result<(), Error> {
        self.call_empty(Method::DELETE, &path("/iam/sessions/{id}", &[session_id]), &[], None::<&()>).await
    }

    /// List a user's access keys.
    pub async fn list_user_access_keys(&self, user: &str) -> Result<ListUserAccessKeysResult, Error> {
        self.call(Method::GET, &path("/iam/users/{name}/keys", &[user]), &[], None::<&()>).await
    }

    /// Create an access key or service account.
    pub async fn create_access_key(&self, user: &str, req: &CreateAccessKeyRequest) -> Result<NewAccessKey, Error> {
        self.call(Method::POST, &path("/iam/users/{name}/keys", &[user]), &[], Some(req)).await
    }

    /// Enable or disable a key.
    pub async fn set_access_key_status(&self, key_id: &str, req: &SetAccessKeyStatusRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, &path("/iam/keys/{id}/status", &[key_id]), &[], Some(req)).await
    }

    /// Delete a key.
    pub async fn delete_access_key(&self, key_id: &str) -> Result<(), Error> {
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
    pub async fn set_policy(&self, req: &SetPolicyRequest) -> Result<(), Error> {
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
    pub async fn validate_policy(&self, req: &ValidatePolicyRequest) -> Result<ValidatePolicyResult, Error> {
        self.call(Method::POST, "/iam/policy-check", &[], Some(req)).await
    }

    /// Known actions, conditions and operators.
    pub async fn get_policy_catalogue(&self) -> Result<serde_json::Value, Error> {
        self.call(Method::GET, "/iam/policy-catalogue", &[], None::<&()>).await
    }

    /// Would this request be allowed?.
    pub async fn simulate_policy(&self, req: &SimulatePolicyRequest) -> Result<SimulatePolicyResult, Error> {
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
    pub async fn update_identity_provider(&self, provider: &str, req: &UpdateIdentityProviderRequest) -> Result<(), Error> {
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
    pub async fn list_access_keys(&self) -> Result<ListAccessKeysResult, Error> {
        self.call(Method::GET, "/security/keys", &[], None::<&()>).await
    }

    /// Every open session.
    pub async fn list_sessions(&self) -> Result<serde_json::Value, Error> {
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

    /// Check all stored data now.
    pub async fn start_disk_check(&self) -> Result<(), Error> {
        self.call_empty(Method::POST, "/cluster/scrub", &[], None::<&()>).await
    }

    /// Start or stop moving data to disks and nodes that were added.
    pub async fn set_rebalancing(&self, req: &SetRebalancingRequest) -> Result<(), Error> {
        self.call_empty(Method::POST, "/cluster/rebalance", &[], Some(req)).await
    }
}
