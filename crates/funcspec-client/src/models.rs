use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

// ---------------------------------------------------------------------------
// API envelope
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiResponse<T> {
    pub data: T,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiListResponse<T> {
    pub data: Vec<T>,
    pub meta: Option<PaginationMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaginationMeta {
    pub page: u32,
    pub per: u32,
    pub total: u32,
    #[serde(default)]
    pub total_pages: u32,
}

// ---------------------------------------------------------------------------
// Auth / User
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserInfo {
    pub id: String,
    pub email: String,
    pub name: String,
    pub org_id: String,
    pub org_name: String,
}

// ---------------------------------------------------------------------------
// Project
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: u64,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub attributes: ProjectAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectAttributes {
    pub name: String,
    pub description: Option<String>,
    pub slug: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// Spec Item
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecItem {
    pub id: u64,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub attributes: SpecItemAttributes,
}

/// A lightweight reference to a release version an item belongs to, as
/// embedded in a spec item's \`release_versions\` array (semver + name only).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseVersionRef {
    #[serde(default)]
    pub semver: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpecItemAttributes {
    pub title: String,
    pub description: Option<String>,
    pub type_of: ItemType,
    pub state: String,
    #[serde(default)]
    pub implementation_status: Option<ImplementationStatus>,
    pub permalink: String,
    pub url: String,
    pub version: u32,
    pub priority: Option<i32>,
    pub position: Option<i32>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub parent_id: Option<u64>,
    pub project_id: u64,
    /// Agent-feedback status: none/pending/in_progress/resolved/escalated.
    #[serde(default)]
    pub feedback_status: Option<String>,
    /// Whether the item is out-of-scope (deprecated).
    #[serde(default)]
    pub deprecated: Option<bool>,
    #[serde(default)]
    pub deprecated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub deprecation_reason: Option<String>,
    /// Release versions this item is a member of (semver + name).
    #[serde(default)]
    pub release_versions: Vec<ReleaseVersionRef>,
    pub review: Option<ReviewSummary>,
    #[serde(default)]
    pub share_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ItemType {
    Functional,
    Technical,
    /// Fallback for any value the server adds later, so a single unexpected
    /// variant never fails the whole response decode.
    #[serde(other)]
    Unknown,
}

impl std::fmt::Display for ItemType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ItemType::Functional => write!(f, "functional"),
            ItemType::Technical => write!(f, "technical"),
            ItemType::Unknown => write!(f, "unknown"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum ImplementationStatus {
    NotStarted,
    InProgress,
    Implemented,
    Verified,
    Released,
    /// Fallback for any value the server adds later.
    #[serde(other)]
    Unknown,
}

impl std::fmt::Display for ImplementationStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ImplementationStatus::NotStarted => write!(f, "not_started"),
            ImplementationStatus::InProgress => write!(f, "in_progress"),
            ImplementationStatus::Implemented => write!(f, "implemented"),
            ImplementationStatus::Verified => write!(f, "verified"),
            ImplementationStatus::Released => write!(f, "released"),
            ImplementationStatus::Unknown => write!(f, "unknown"),
        }
    }
}

// ---------------------------------------------------------------------------
// Review
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewSummary {
    pub coverage_score: Option<f64>,
    pub verdict: Option<String>,
    pub review_type: Option<String>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub fresh: Option<bool>,
    // Tech-review fields (review_type == "tech_review")
    pub coverage_map: Option<serde_json::Value>,
    pub gaps: Option<Vec<String>>,
    pub suggestions: Option<Vec<String>>,
    // Func-review fields (review_type == "func_review")
    #[serde(default)]
    pub ambiguities: Option<Vec<String>>,
    #[serde(default)]
    pub missing_acceptance_criteria: Option<Vec<String>>,
    #[serde(default)]
    pub decomposition_suggestions: Option<Vec<String>>,
    #[serde(default)]
    pub clarity_score: Option<f64>,
    #[serde(default)]
    pub completeness_score: Option<f64>,
    #[serde(default)]
    pub testability_score: Option<f64>,
    // Shared
    #[serde(default)]
    pub risks: Option<Vec<String>>,
}

/// Returned by `POST /projects/:id/work_package/:id/review`.
/// The API does not include a top-level `id` field.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Review {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub attributes: ReviewAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewAttributes {
    #[serde(default)]
    pub coverage_score: Option<f64>,
    #[serde(default)]
    pub collective_coverage_score: Option<f64>,
    #[serde(default)]
    pub verdict: Option<String>,
    #[serde(default)]
    pub tech_item_id: Option<u64>,
    #[serde(default)]
    pub tech_item_title: Option<String>,
    #[serde(default)]
    pub func_item_ids: Vec<u64>,
    #[serde(default)]
    pub functional_requirements_parsed: Vec<String>,
    /// Map of requirement → coverage entry (status, covered_by, notes).
    #[serde(default)]
    pub coverage_map: std::collections::HashMap<String, serde_json::Value>,
    #[serde(default)]
    pub gaps: Vec<String>,
    #[serde(default)]
    pub suggestions: Vec<String>,
    #[serde(default)]
    pub risks: Vec<String>,
    #[serde(default)]
    pub reviewed_at: Option<DateTime<Utc>>,
}

// ---------------------------------------------------------------------------
// AI — Proposal
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: u64,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub attributes: ProposalAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProposalAttributes {
    pub spec_item_id: u64,
    pub original_description: Option<String>,
    pub proposed_description: Option<String>,
    pub rationale: Option<String>,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// AI — Tech Proposals
// ---------------------------------------------------------------------------

/// A single proposed technical spec item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechProposal {
    pub title: String,
    pub description: Option<String>,
    pub type_of: String,
    pub rationale: Option<String>,
}

/// Collection of tech spec proposals generated from a functional item.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechProposals {
    pub functional_item_id: u64,
    pub functional_item_permalink: String,
    #[serde(default)]
    pub proposals: Vec<TechProposal>,
}

// ---------------------------------------------------------------------------
// Audit
// ---------------------------------------------------------------------------

/// A code-audit result. The server returns a flat `data` object (not the
/// `{id,type,attributes}` envelope used elsewhere), so this maps the fields
/// directly. Unknown/absent fields are tolerated via `#[serde(default)]`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditResult {
    pub id: u64,
    /// e.g. "implemented", "partial", "not_implemented".
    #[serde(default)]
    pub status_recommendation: String,
    /// e.g. "high", "medium", "low".
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub files_discovered: u64,
    #[serde(default)]
    pub coverage_percentage: f64,
    #[serde(default)]
    pub criteria_coverage: Vec<CriterionCoverage>,
    #[serde(default)]
    pub notes: String,
    pub created_at: DateTime<Utc>,
}

/// Per-acceptance-criterion coverage within an [`AuditResult`].
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CriterionCoverage {
    #[serde(default)]
    pub criterion: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub evidence: Vec<CriterionEvidence>,
}

/// A single file/line evidence entry for a criterion.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CriterionEvidence {
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub lines: String,
    #[serde(default)]
    pub note: String,
}

// ---------------------------------------------------------------------------
// Snapshot
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub id: u64,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub attributes: SnapshotAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotAttributes {
    #[serde(default)]
    pub project_id: Option<u64>,
    pub name: String,
    pub description: Option<String>,
    /// Full spec items — present in older single-snapshot responses, absent in
    /// current create/show responses (which return counts instead).
    #[serde(default)]
    pub spec_items: Vec<SpecItem>,
    /// Number of spec items captured — returned by create/show (metadata: true).
    #[serde(default)]
    pub item_count: Option<u64>,
    /// Number of dependency edges captured — returned by create/show (metadata: true).
    #[serde(default)]
    pub edge_count: Option<u64>,
    #[serde(default)]
    pub git_sha: Option<String>,
    pub created_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// ---------------------------------------------------------------------------
// Release version
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseVersion {
    pub id: u64,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub attributes: ReleaseVersionAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseVersionAttributes {
    pub name: Option<String>,
    pub semver: String,
    #[serde(default)]
    pub lifecycle_state: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub branch: Option<String>,
    #[serde(default)]
    pub item_count: Option<u64>,
    /// Member items — present when the version is fetched with items: true (show).
    #[serde(default)]
    pub items: Vec<VersionMember>,
    #[serde(default)]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

/// A spec item that is a member of a release version.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionMember {
    pub id: u64,
    pub permalink: String,
    pub title: String,
    pub type_of: String,
    pub state: String,
    pub implementation_status: String,
    #[serde(default)]
    pub parent_id: Option<u64>,
    #[serde(default)]
    pub position: Option<i64>,
    #[serde(default)]
    pub deprecated: Option<bool>,
}

// ---------------------------------------------------------------------------
// Implementation report-back (T-511 ingest contract)
// ---------------------------------------------------------------------------

/// Batch implementation report-back payload. Maps 1:1 to the server's
/// POST /projects/:pid/implementation_reports endpoint.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImplementationReport {
    /// Release version (semver "1.2.0" or numeric id) to scope the report +
    /// link newly-created items to.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_version: Option<String>,
    #[serde(default)]
    pub items: Vec<ReportItem>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub new_items: Vec<ReportNewItem>,
}

/// One existing spec item in a report-back payload.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReportItem {
    pub permalink: String,
    /// Target implementation status; server steps the state machine to reach it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drift: Option<ReportDrift>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
}

/// Drift detail for a reported item.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReportDrift {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub summary: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diff: Option<String>,
}

/// A newly-created item discovered during implementation.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ReportNewItem {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// "functional" or "technical"; server defaults to functional.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_of: Option<String>,
}

/// Server response from an implementation report-back.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ImplementationReportResult {
    #[serde(default)]
    pub report_id: Option<u64>,
    #[serde(default)]
    pub items_processed: u64,
    #[serde(default)]
    pub new_items_created: u64,
    #[serde(default)]
    pub new_item_ids: Vec<u64>,
    #[serde(default)]
    pub errors: Vec<String>,
}

// ---------------------------------------------------------------------------
// Version diff (T-509)
// ---------------------------------------------------------------------------

/// Result of comparing two release versions by membership.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VersionDiff {
    pub from: VersionDiffSide,
    pub to: VersionDiffSide,
    #[serde(default)]
    pub added: Vec<VersionDiffItem>,
    #[serde(default)]
    pub removed: Vec<VersionDiffItem>,
    #[serde(default)]
    pub changed: Vec<VersionDiffItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VersionDiffSide {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub semver: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct VersionDiffItem {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub permalink: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub implementation_status: Option<String>,
}

// ---------------------------------------------------------------------------
// Async job reference (F-463: review/func_review 202 response)
// ---------------------------------------------------------------------------

/// The 202 response from an async endpoint: { data: { job_id, status } }.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AsyncJobRef {
    #[serde(default)]
    pub job_id: Option<u64>,
    #[serde(default)]
    pub status: Option<String>,
}

// Job
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: u64,
    /// The batch_jobs endpoint returns a FLAT object (no JSON-API type wrapper),
    /// so `type` is optional and the job fields flatten into `attributes`.
    #[serde(rename = "type", default)]
    pub resource_type: String,
    #[serde(flatten)]
    pub attributes: JobAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobAttributes {
    pub job_type: String,
    pub status: JobStatus,
    /// Progress is polymorphic server-side: a float percentage for some job
    /// types, a structured object (e.g. { item_id, verdict, ... }) for review
    /// jobs. Accept any JSON value so polling never fails to decode.
    #[serde(default)]
    pub progress: Option<serde_json::Value>,
    #[serde(default)]
    pub result: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum JobStatus {
    Queued,
    Pending,
    Running,
    Completed,
    Failed,
    /// Fallback for any value the server adds later.
    #[serde(other)]
    Unknown,
}

impl std::fmt::Display for JobStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobStatus::Queued => write!(f, "queued"),
            JobStatus::Pending => write!(f, "pending"),
            JobStatus::Running => write!(f, "running"),
            JobStatus::Completed => write!(f, "completed"),
            JobStatus::Failed => write!(f, "failed"),
            JobStatus::Unknown => write!(f, "unknown"),
        }
    }
}

// ---------------------------------------------------------------------------
// Usage Log (flat row returned by /projects/:id/usage/logs)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageLogEntry {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub llm_model: String,
    #[serde(default)]
    pub action_type: String,
    #[serde(default)]
    pub spec_item_id: Option<u64>,
    #[serde(default)]
    pub spec_item_title: Option<String>,
    #[serde(default)]
    pub input_tokens: u64,
    #[serde(default)]
    pub output_tokens: u64,
    #[serde(default)]
    pub estimated_cost_cents: u64,
    #[serde(default)]
    pub created_at: String,
}

// ---------------------------------------------------------------------------
// Request params
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Serialize)]
pub struct CreateProjectParams {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct UpdateProjectParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct CreateItemParams {
    pub title: String,
    pub type_of: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct UpdateItemParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub implementation_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<String>,
    /// Some(Some(id)) = set parent, Some(None) = clear parent, None = no change
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<serde_json::Value>,
}

#[derive(Debug, Default, Serialize)]
pub struct CreateReviewParams {
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
}

#[derive(Debug, Default, Serialize)]
pub struct LinkCommitParams {
    pub sha: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub committed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agent_run_id: Option<u64>,
}

#[derive(Debug, Default, Serialize)]
pub struct RecordRunParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub provider: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// Freeform implementation note / drift text. Stored server-side as the
    /// run's prompt_text; must NOT be routed into `status` (that field is
    /// validated against the fixed run-status enum). See T-582.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt_text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_tokens: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instruction_version: Option<u32>,
}

/// Minimal response from `POST /work_package/:id/record_run`.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AgentRun {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub spec_item_id: Option<u64>,
    #[serde(default)]
    pub status: Option<String>,
}

// ---------------------------------------------------------------------------
// Query filters
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct ItemFilter {
    pub type_of: Option<ItemType>,
    pub status: Option<ImplementationStatus>,
    pub tag: Option<String>,
    pub q: Option<String>,
    pub has_review: Option<bool>,
    pub review_verdict: Option<String>,
    pub parent_id: Option<u64>,
    pub sort: Option<String>,
    pub page: Option<u32>,
    pub per: Option<u32>,
    /// Workflow state filter (inbox/draft/accepted/integrated).
    pub state: Option<String>,
    /// Include out-of-scope (deprecated) items when true.
    pub include_deprecated: Option<bool>,
    /// Scope to a release version's members (semver or id).
    pub release_version: Option<String>,
}

impl ItemFilter {
    pub fn to_query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(ref t) = self.type_of {
            pairs.push(("type_of".into(), t.to_string()));
        }
        if let Some(ref s) = self.status {
            pairs.push(("implementation_status".into(), s.to_string()));
        }
        if let Some(ref tag) = self.tag {
            pairs.push(("tag".into(), tag.clone()));
        }
        if let Some(ref q) = self.q {
            pairs.push(("q".into(), q.clone()));
        }
        if let Some(true) = self.has_review {
            pairs.push(("has_review".into(), "true".into()));
        }
        if let Some(ref v) = self.review_verdict {
            pairs.push(("review_verdict".into(), v.clone()));
        }
        if let Some(id) = self.parent_id {
            pairs.push(("parent_id".into(), id.to_string()));
        }
        if let Some(ref s) = self.sort {
            pairs.push(("sort".into(), s.clone()));
        }
        if let Some(p) = self.page {
            pairs.push(("page".into(), p.to_string()));
        }
        if let Some(p) = self.per {
            pairs.push(("per".into(), p.to_string()));
        }
        if let Some(ref st) = self.state {
            pairs.push(("state".into(), st.clone()));
        }
        if let Some(true) = self.include_deprecated {
            pairs.push(("include_deprecated".into(), "true".into()));
        }
        if let Some(ref rv) = self.release_version {
            pairs.push(("release_version".into(), rv.clone()));
        }
        pairs
    }
}

// ---------------------------------------------------------------------------
// Stats
// ---------------------------------------------------------------------------

/// Returned by `GET /projects/:id/stats` (inside `{"data": {...}}`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectStats {
    #[serde(rename = "type", default)]
    pub resource_type: Option<String>,
    pub spec_items: StatsSpecItems,
    pub reviews: StatsReviews,
    pub coverage: StatsCoverage,
    pub recent_activity: StatsRecentActivity,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatsSpecItems {
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub by_type: std::collections::HashMap<String, u32>,
    #[serde(default)]
    pub by_state: std::collections::HashMap<String, u32>,
    #[serde(default)]
    pub by_implementation: std::collections::HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatsReviews {
    #[serde(default)]
    pub tech_reviewed: i32,
    #[serde(default)]
    pub tech_unreviewed: i32,
    #[serde(default)]
    pub func_reviewed: i32,
    #[serde(default)]
    pub func_unreviewed: i32,
    #[serde(default)]
    pub avg_tech_score: Option<f64>,
    #[serde(default)]
    pub avg_func_score: Option<f64>,
    #[serde(default)]
    pub by_verdict: std::collections::HashMap<String, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatsCoverage {
    #[serde(default)]
    pub functional_with_tech: u32,
    #[serde(default)]
    pub functional_without_tech: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct StatsRecentActivity {
    #[serde(default)]
    pub items_updated_24h: u32,
    #[serde(default)]
    pub reviews_24h: u32,
    #[serde(default)]
    pub agent_runs_24h: u32,
}

/// Flat summary returned by GET /projects/:id/usage (no JSON:API wrapper).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UsageStats {
    #[serde(default)]
    pub year: i32,
    #[serde(default)]
    pub month: u32,
    #[serde(default)]
    pub total_calls: u64,
    #[serde(default)]
    pub total_tokens: u64,
    #[serde(default)]
    pub total_cost_cents: u64,
    #[serde(default)]
    pub by_action_type: Vec<ActionTypeUsage>,
    #[serde(default)]
    pub by_model: Vec<ModelUsage>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActionTypeUsage {
    #[serde(default)]
    pub action_type: String,
    #[serde(default)]
    pub call_count: u64,
    #[serde(default)]
    pub total_input_tokens: u64,
    #[serde(default)]
    pub total_output_tokens: u64,
    #[serde(default)]
    pub total_cost_cents: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ModelUsage {
    #[serde(default)]
    pub llm_model: String,
    #[serde(default)]
    pub call_count: u64,
    #[serde(default)]
    pub total_input_tokens: u64,
    #[serde(default)]
    pub total_output_tokens: u64,
    #[serde(default)]
    pub total_cost_cents: u64,
}

// ---------------------------------------------------------------------------
// Usage filter
// ---------------------------------------------------------------------------

#[derive(Debug, Default)]
pub struct UsageFilter {
    pub year: Option<i32>,
    pub month: Option<u32>,
    pub action_type: Option<String>,
    pub page: Option<u32>,
    pub per: Option<u32>,
}

impl UsageFilter {
    pub fn to_query_pairs(&self) -> Vec<(String, String)> {
        let mut pairs = Vec::new();
        if let Some(y) = self.year {
            pairs.push(("year".into(), y.to_string()));
        }
        if let Some(m) = self.month {
            pairs.push(("month".into(), m.to_string()));
        }
        if let Some(ref a) = self.action_type {
            pairs.push(("action_type".into(), a.clone()));
        }
        if let Some(p) = self.page {
            pairs.push(("page".into(), p.to_string()));
        }
        if let Some(p) = self.per {
            pairs.push(("per".into(), p.to_string()));
        }
        pairs
    }
}

// ---------------------------------------------------------------------------
// Snapshot diff
// ---------------------------------------------------------------------------

/// A single modified item in a snapshot diff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiffModified {
    pub permalink: String,
    pub before: serde_json::Value,
    pub after: serde_json::Value,
    pub changes: std::collections::HashMap<String, serde_json::Value>,
}

/// Spec-item changes in a snapshot diff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiffItems {
    pub added: Vec<serde_json::Value>,
    pub removed: Vec<serde_json::Value>,
    pub modified: Vec<SnapshotDiffModified>,
}

/// Edge changes in a snapshot diff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiffEdges {
    pub added: Vec<serde_json::Value>,
    pub removed: Vec<serde_json::Value>,
}

/// Summary counts in a snapshot diff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiffSummary {
    pub items_added: u32,
    pub items_removed: u32,
    pub items_modified: u32,
    pub edges_added: u32,
    pub edges_removed: u32,
}

/// Diff between a snapshot and the current project state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotDiff {
    pub spec_items: SnapshotDiffItems,
    pub edges: SnapshotDiffEdges,
    pub summary: SnapshotDiffSummary,
}

// ---------------------------------------------------------------------------
// AuditRun
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRun {
    pub id: u64,
    pub name: Option<String>,
    pub state: String,
    pub requested_concurrency: u32,
    pub effective_concurrency: u32,
    pub filter_criteria: Option<serde_json::Value>,
    /// F-517/F-293: the release version this run is scoped to (if any).
    #[serde(default)]
    pub release_version_id: Option<u64>,
    /// F-517/F-293: the code branch audited (snapshotted from the version's
    /// branch at creation). Null = the repository's default branch was used.
    #[serde(default)]
    pub audit_branch: Option<String>,
    pub created_by_user_id: Option<u64>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub stats: AuditRunStats,
    #[serde(default)]
    pub items: Vec<AuditRunItem>,
    pub page: Option<u32>,
    pub total_pages: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AuditRunStats {
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub pending: u32,
    #[serde(default)]
    pub running: u32,
    #[serde(default)]
    pub done: u32,
    #[serde(default)]
    pub failed: u32,
    #[serde(default)]
    pub failed_permanently: u32,
    #[serde(default)]
    pub cancelled: u32,
    #[serde(default)]
    pub improved: u32,
    #[serde(default)]
    pub regressed: u32,
    #[serde(default)]
    pub unchanged: u32,
    pub avg_score_before: Option<f64>,
    pub avg_score_after: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditRunItem {
    pub id: u64,
    pub spec_item_id: u64,
    pub permalink: Option<String>,
    pub title: Option<String>,
    pub state: String,
    #[serde(default)]
    pub attempt_count: u32,
    pub old_score: Option<f64>,
    pub new_score: Option<f64>,
    pub delta: Option<f64>,
    pub verdict: Option<String>,
    pub top_gaps: Option<serde_json::Value>,
    pub error_message: Option<String>,
    pub updated_at: DateTime<Utc>,
}

// ---------------------------------------------------------------------------
// Request params — AuditRun
// ---------------------------------------------------------------------------

#[derive(Debug, Default, Serialize)]
pub struct CreateRunParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub type_of: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub score_below: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub item_ids: Vec<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub concurrency: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub no_start: Option<bool>,
    /// F-517/F-293: scope the run to a release version (semver like "0.1.0" or
    /// its id). The server scopes to that version's member items and sets
    /// audit_branch from the version's branch, so the audit targets that code.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub release_version: Option<String>,
    /// Acknowledges a multi-item run. The server rejects a create resolving to
    /// more than one item unless this is set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed: Option<bool>,
}

#[derive(Debug, Default, Serialize)]
pub struct UpdateRunParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

/// Result of `POST /runs/preview` — the item set a create would resolve to,
/// without persisting a run. `items` is capped server-side; `count` is exact.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunPreview {
    pub count: u32,
    #[serde(default)]
    pub truncated: bool,
    pub filter_criteria: Option<serde_json::Value>,
    #[serde(default)]
    pub items: Vec<RunPreviewItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunPreviewItem {
    pub id: u64,
    pub permalink: Option<String>,
    pub title: Option<String>,
    pub type_of: Option<String>,
}

// ---------------------------------------------------------------------------
// Request params — Snapshot
// ---------------------------------------------------------------------------

#[derive(Debug, Serialize)]
pub struct CreateSnapshotParams {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

// ---------------------------------------------------------------------------
// Comments
// ---------------------------------------------------------------------------

/// A lightweight user reference embedded in a comment (author / resolver).
#[derive(Debug, Clone, Deserialize)]
pub struct CommentUser {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

/// A spec-item comment as returned by the API (flat JSON, not JSON:API-nested).
#[derive(Debug, Clone, Deserialize)]
pub struct Comment {
    #[serde(default)]
    pub id: Option<u64>,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub resolved: bool,
    #[serde(default)]
    pub author: Option<CommentUser>,
    #[serde(default)]
    pub resolved_by: Option<CommentUser>,
    #[serde(default)]
    pub resolved_at: Option<String>,
    #[serde(default)]
    pub created_at: Option<String>,
    #[serde(default)]
    pub updated_at: Option<String>,
}

/// Request body for creating/updating a comment: {"comment":{"body":...}}.
#[derive(Debug, Serialize)]
pub struct CommentBody {
    pub body: String,
}

#[derive(Debug, Serialize)]
pub struct CommentParams {
    pub comment: CommentBody,
}

// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Dependency Edge (Graph)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyEdge {
    pub id: u64,
    #[serde(rename = "type")]
    pub resource_type: String,
    pub attributes: DependencyEdgeAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyEdgeAttributes {
    pub source_id: u64,
    pub target_id: u64,
    pub edge_type: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateEdgeParams {
    pub source_id: u64,
    pub target_id: u64,
    pub edge_type: String,
}

// ---------------------------------------------------------------------------
// Agent Instructions
// ---------------------------------------------------------------------------

/// Content returned by the agent_instructions endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentInstructions {
    pub content: String,
}

// Export
// ---------------------------------------------------------------------------

/// Data returned by the export API.
#[derive(Debug)]
pub enum ExportData {
    /// Text-based format (markdown, json, csv, html).
    Text(String),
    /// Binary format (pdf, docx).
    Binary(Vec<u8>),
}

// ---------------------------------------------------------------------------
// Import
// ---------------------------------------------------------------------------

/// One item in an import payload — used both for the parsed items returned by
/// `preview_import` and as the request body elements for `commit_import`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportItem {
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub type_of: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i64>,
}

/// Response from `POST .../import/preview`.
/// Wrapped in `ApiResponse<ImportPreview>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreview {
    #[serde(rename = "type", default)]
    pub resource_type: String,
    pub attributes: ImportPreviewAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportPreviewAttributes {
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub total: u32,
    #[serde(default)]
    pub functional_count: u32,
    #[serde(default)]
    pub technical_count: u32,
    #[serde(default)]
    pub duplicate_titles: Vec<String>,
    /// Parsed items from the file — same shape as the `commit_import` request body.
    #[serde(default)]
    pub items: Vec<ImportItem>,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Response from `POST .../import/commit`.
/// Wrapped in `ApiResponse<ImportResult>`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResult {
    #[serde(rename = "type", default)]
    pub resource_type: String,
    pub attributes: ImportResultAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResultAttributes {
    #[serde(default)]
    pub created: u32,
    #[serde(default)]
    pub items: Vec<ImportResultItem>,
}

/// A single item created by `commit_import`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportResultItem {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub permalink: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub type_of: String,
}

// ---------------------------------------------------------------------------
// Document import sessions (T-540 server / T-528 client)
//
// These endpoints return top-level JSON (NOT wrapped in `data:`).
// ---------------------------------------------------------------------------

/// Response from `POST /projects/:id/import/upload` (201).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentUpload {
    pub session_id: u64,
    #[serde(default)]
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_filename: Option<String>,
    #[serde(default)]
    pub sections_count: u64,
    #[serde(default)]
    pub warnings: Vec<String>,
}

/// Response from `POST .../import/sessions/:sid/{extract,enrich}` (202).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportStageStarted {
    #[serde(default)]
    pub session_id: u64,
    #[serde(default)]
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
}

/// A candidate item extracted from a document. Also the element type of the
/// optional commit body; `included: Some(false)` skips the item on commit.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentImportItem {
    #[serde(default)]
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default)]
    pub type_of: String,
    /// LLM confidence — kept as raw JSON (number or label) so decode never fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub confidence: Option<serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parent_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub position: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub included: Option<bool>,
}

/// Lifecycle of a document import session:
/// uploaded -> extracting -> reviewing -> committing -> committed, plus failed / cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportSessionStatus {
    Uploaded,
    Extracting,
    Reviewing,
    Committing,
    Committed,
    Failed,
    Cancelled,
    #[serde(other)]
    Unknown,
}

impl ImportSessionStatus {
    /// True when a background extract/enrich run is no longer in progress.
    pub fn is_settled(self) -> bool {
        !matches!(
            self,
            ImportSessionStatus::Extracting | ImportSessionStatus::Committing
        )
    }
}

impl std::fmt::Display for ImportSessionStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            ImportSessionStatus::Uploaded => "uploaded",
            ImportSessionStatus::Extracting => "extracting",
            ImportSessionStatus::Reviewing => "reviewing",
            ImportSessionStatus::Committing => "committing",
            ImportSessionStatus::Committed => "committed",
            ImportSessionStatus::Failed => "failed",
            ImportSessionStatus::Cancelled => "cancelled",
            ImportSessionStatus::Unknown => "unknown",
        };
        f.write_str(s)
    }
}

/// Response from `GET /projects/:id/import/sessions/:sid`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportSession {
    pub session_id: u64,
    pub status: ImportSessionStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub original_filename: Option<String>,
    #[serde(default)]
    pub items: Vec<DocumentImportItem>,
    #[serde(default)]
    pub item_count: u64,
    #[serde(default)]
    pub cost_cents: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_limit_cents: Option<u64>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
}

/// Response from `POST .../import/sessions/:sid/commit` (201).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentImportCommit {
    #[serde(default)]
    pub session_id: u64,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub created: u32,
    #[serde(default)]
    pub items: Vec<ImportResultItem>,
}

// ---------------------------------------------------------------------------
// ProjectRepository
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRepository {
    pub id: u64,
    #[serde(rename = "type", default)]
    pub resource_type: String,
    pub attributes: ProjectRepositoryAttributes,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectRepositoryAttributes {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub github_url: String,
    #[serde(default)]
    pub branch: String,
    #[serde(default)]
    pub status: String,
    #[serde(default)]
    pub is_primary: bool,
    #[serde(default)]
    pub sync_frequency: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_sync_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit_sha: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_message: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CreateRepositoryParams {
    pub github_url: String,
    pub branch: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sync_frequency: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UpdateRepositoryParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sync_frequency: Option<String>,
}

// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_run_params_serializes_confirmed_when_set() {
        let p = CreateRunParams {
            confirmed: Some(true),
            ..Default::default()
        };
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.contains("\"confirmed\":true"), "got: {json}");
    }

    #[test]
    fn create_run_params_omits_confirmed_when_none() {
        let p = CreateRunParams::default();
        let json = serde_json::to_string(&p).unwrap();
        assert!(!json.contains("confirmed"), "got: {json}");
    }

    #[test]
    fn item_type_display() {
        assert_eq!(ItemType::Functional.to_string(), "functional");
        assert_eq!(ItemType::Technical.to_string(), "technical");
    }

    #[test]
    fn item_type_serde_roundtrip() {
        let json = r#""functional""#;
        let t: ItemType = serde_json::from_str(json).unwrap();
        assert_eq!(t, ItemType::Functional);
        assert_eq!(serde_json::to_string(&t).unwrap(), json);
    }

    #[test]
    fn impl_status_display() {
        assert_eq!(ImplementationStatus::NotStarted.to_string(), "not_started");
        assert_eq!(ImplementationStatus::InProgress.to_string(), "in_progress");
        assert_eq!(ImplementationStatus::Implemented.to_string(), "implemented");
        assert_eq!(ImplementationStatus::Verified.to_string(), "verified");
        assert_eq!(ImplementationStatus::Released.to_string(), "released");
    }

    #[test]
    fn impl_status_serde_roundtrip() {
        let json = r#""in_progress""#;
        let s: ImplementationStatus = serde_json::from_str(json).unwrap();
        assert_eq!(s, ImplementationStatus::InProgress);
    }

    #[test]
    fn impl_status_verified_released_roundtrip() {
        let v: ImplementationStatus = serde_json::from_str(r#""verified""#).unwrap();
        assert_eq!(v, ImplementationStatus::Verified);
        let r: ImplementationStatus = serde_json::from_str(r#""released""#).unwrap();
        assert_eq!(r, ImplementationStatus::Released);
        assert_eq!(serde_json::to_string(&v).unwrap(), r#""verified""#);
        assert_eq!(serde_json::to_string(&r).unwrap(), r#""released""#);
    }

    #[test]
    fn link_commit_params_skips_none_fields() {
        let p = LinkCommitParams {
            sha: "abc123".into(),
            ..Default::default()
        };
        let json = serde_json::to_string(&p).unwrap();
        assert!(json.contains("abc123"));
        assert!(!json.contains("message"));
        assert!(!json.contains("source"));
    }

    #[test]
    fn record_run_params_skips_none_fields() {
        let p = RecordRunParams::default();
        let json = serde_json::to_string(&p).unwrap();
        assert_eq!(json, "{}");
    }

    #[test]
    fn agent_run_deserialize_with_id() {
        let json = r#"{"data": {"id": 9, "spec_item_id": 756, "status": "pending"}}"#;
        let resp: serde_json::Value = serde_json::from_str(json).unwrap();
        let id = resp
            .get("data")
            .and_then(|d| d.get("id"))
            .and_then(|v| v.as_u64());
        assert_eq!(id, Some(9));
    }

    #[test]
    fn agent_run_deserialize_missing_id() {
        let json = r#"{"data": {"spec_item_id": 756}}"#;
        let resp: serde_json::Value = serde_json::from_str(json).unwrap();
        let id = resp
            .get("data")
            .and_then(|d| d.get("id"))
            .and_then(|v| v.as_u64());
        assert_eq!(id, None);
    }

    #[test]
    fn job_status_display() {
        assert_eq!(JobStatus::Pending.to_string(), "pending");
        assert_eq!(JobStatus::Completed.to_string(), "completed");
        assert_eq!(JobStatus::Failed.to_string(), "failed");
    }

    #[test]
    fn project_deserialize() {
        let json = r#"{
            "id": 42,
            "type": "project",
            "attributes": {
                "name": "My Project",
                "description": "desc",
                "slug": "my-project",
                "created_at": "2024-01-01T00:00:00Z",
                "updated_at": "2024-06-01T00:00:00Z"
            }
        }"#;
        let p: Project = serde_json::from_str(json).unwrap();
        assert_eq!(p.id, 42);
        assert_eq!(p.attributes.name, "My Project");
        assert_eq!(p.attributes.slug, "my-project");
    }

    #[test]
    fn spec_item_deserialize_minimal() {
        let json = r#"{
            "id": 1,
            "type": "spec_item",
            "attributes": {
                "title": "Feature X",
                "description": null,
                "type_of": "functional",
                "state": "active",
                "implementation_status": "not_started",
                "permalink": "F-1",
                "url": "https://funcspec.net/items/1",
                "version": 1,
                "priority": null,
                "position": null,
                "tags": [],
                "parent_id": null,
                "project_id": 1,
                "review": null,
                "created_at": "2024-01-01T00:00:00Z",
                "updated_at": "2024-01-01T00:00:00Z"
            }
        }"#;
        let item: SpecItem = serde_json::from_str(json).unwrap();
        assert_eq!(item.id, 1);
        assert_eq!(item.attributes.permalink, "F-1");
        assert_eq!(item.attributes.type_of, ItemType::Functional);
        assert_eq!(
            item.attributes.implementation_status,
            Some(ImplementationStatus::NotStarted)
        );
    }

    #[test]
    fn spec_item_with_review_deserialize() {
        let json = r#"{
            "id": 5,
            "type": "spec_item",
            "attributes": {
                "title": "Auth flow",
                "description": "Login/logout",
                "type_of": "technical",
                "state": "active",
                "implementation_status": "implemented",
                "permalink": "T-5",
                "url": "https://funcspec.net/items/5",
                "version": 2,
                "priority": 1,
                "position": 1,
                "tags": ["auth", "backend"],
                "parent_id": null,
                "project_id": 1,
                "review": {
                    "id": 10,
                    "coverage_score": 85.5,
                    "verdict": "looks good",
                    "updated_at": "2024-06-01T00:00:00Z"
                },
                "created_at": "2024-01-01T00:00:00Z",
                "updated_at": "2024-06-01T00:00:00Z"
            }
        }"#;
        let item: SpecItem = serde_json::from_str(json).unwrap();
        let review = item.attributes.review.unwrap();
        assert_eq!(review.coverage_score, Some(85.5));
        assert_eq!(review.verdict.as_deref(), Some("looks good"));
    }

    #[test]
    fn api_list_response_deserialize() {
        let json = r#"{
            "data": [],
            "meta": {"page": 1, "per": 25, "total": 0, "total_pages": 0}
        }"#;
        let resp: ApiListResponse<Project> = serde_json::from_str(json).unwrap();
        assert!(resp.data.is_empty());
        let meta = resp.meta.unwrap();
        assert_eq!(meta.page, 1);
        assert_eq!(meta.total, 0);
    }

    #[test]
    fn api_list_response_no_meta() {
        let json = r#"{"data": [], "meta": null}"#;
        let resp: ApiListResponse<Project> = serde_json::from_str(json).unwrap();
        assert!(resp.meta.is_none());
    }

    #[test]
    fn item_filter_to_query_pairs_empty() {
        let filter = ItemFilter::default();
        assert!(filter.to_query_pairs().is_empty());
    }

    #[test]
    fn item_filter_sort_param() {
        let filter = ItemFilter {
            sort: Some("score".into()),
            ..Default::default()
        };
        let pairs = filter.to_query_pairs();
        assert!(pairs.iter().any(|(k, v)| k == "sort" && v == "score"));
    }

    #[test]
    fn project_stats_deserialize() {
        let json = r#"{
            "type": "project_stats",
            "spec_items": {
                "total": 42,
                "by_type": {"functional": 12, "technical": 30},
                "by_state": {"inbox": 42},
                "by_implementation": {"implemented": 28, "in_progress": 8, "not_started": 6}
            },
            "reviews": {
                "tech_reviewed": 30,
                "tech_unreviewed": 0,
                "func_reviewed": 5,
                "func_unreviewed": 7,
                "avg_tech_score": 87.2,
                "avg_func_score": null,
                "by_verdict": {"pass": 20, "needs_refinement": 12, "major_gaps": 3}
            },
            "coverage": {
                "functional_with_tech": 5,
                "functional_without_tech": 7
            },
            "recent_activity": {
                "items_updated_24h": 2,
                "reviews_24h": 3,
                "agent_runs_24h": 0
            }
        }"#;
        let s: ProjectStats = serde_json::from_str(json).unwrap();
        assert_eq!(s.spec_items.total, 42);
        assert_eq!(s.spec_items.by_type.get("functional"), Some(&12u32));
        assert_eq!(s.spec_items.by_type.get("technical"), Some(&30u32));
        assert_eq!(
            s.spec_items.by_implementation.get("implemented"),
            Some(&28u32)
        );
        assert_eq!(s.reviews.tech_reviewed, 30);
        assert_eq!(s.reviews.avg_tech_score, Some(87.2));
        assert_eq!(s.reviews.avg_func_score, None);
        assert_eq!(s.reviews.by_verdict.get("pass"), Some(&20u32));
        assert_eq!(s.reviews.by_verdict.get("needs_refinement"), Some(&12u32));
        assert_eq!(s.coverage.functional_with_tech, 5);
        assert_eq!(s.recent_activity.items_updated_24h, 2);
        assert_eq!(s.recent_activity.reviews_24h, 3);
    }

    #[test]
    fn project_stats_negative_unreviewed() {
        // Server can return negative values when review count exceeds item count (server bug).
        // The client must accept them rather than panic.
        let json = r#"{
            "type": "project_stats",
            "spec_items": {"total": 90, "by_type": {}, "by_state": {}, "by_implementation": {}},
            "reviews": {
                "tech_reviewed": 92,
                "tech_unreviewed": -2,
                "func_reviewed": 0,
                "func_unreviewed": 0,
                "avg_tech_score": null,
                "avg_func_score": null,
                "by_verdict": {}
            },
            "coverage": {"functional_with_tech": 0, "functional_without_tech": 0},
            "recent_activity": {"items_updated_24h": 0, "reviews_24h": 0, "agent_runs_24h": 0}
        }"#;
        let s: ProjectStats = serde_json::from_str(json).unwrap();
        assert_eq!(s.reviews.tech_reviewed, 92);
        assert_eq!(s.reviews.tech_unreviewed, -2);
    }

    #[test]
    fn usage_stats_deserialize() {
        let json = r#"{
            "year": 2026,
            "month": 3,
            "total_calls": 120,
            "total_tokens": 45200,
            "total_cost_cents": 1234,
            "by_action_type": [
                {"action_type": "review", "call_count": 80,
                 "total_input_tokens": 20000, "total_output_tokens": 10000,
                 "total_cost_cents": 800}
            ],
            "by_model": [
                {"llm_model": "gpt-4o", "call_count": 80,
                 "total_input_tokens": 20000, "total_output_tokens": 10000,
                 "total_cost_cents": 800}
            ]
        }"#;
        let s: UsageStats = serde_json::from_str(json).unwrap();
        assert_eq!(s.year, 2026);
        assert_eq!(s.month, 3);
        assert_eq!(s.total_tokens, 45200);
        assert_eq!(s.total_cost_cents, 1234);
        assert_eq!(s.by_action_type.len(), 1);
        assert_eq!(s.by_action_type[0].action_type, "review");
        assert_eq!(s.by_model[0].llm_model, "gpt-4o");
    }

    #[test]
    fn review_attributes_with_ai_fields_deserialize() {
        let json = r#"{
            "data": {
                "type": "review",
                "attributes": {
                    "coverage_score": 87.5,
                    "collective_coverage_score": null,
                    "verdict": "pass",
                    "tech_item_id": 10,
                    "tech_item_title": "JWT service",
                    "func_item_ids": [5],
                    "functional_requirements_parsed": ["Login", "logout", "reset"],
                    "coverage_map": {
                        "Authentication flow": {"status": "covered", "covered_by": "JWT service", "notes": ""}
                    },
                    "gaps": ["Missing edge case for expired tokens"],
                    "suggestions": ["Add retry logic"],
                    "risks": ["Token expiry race condition"],
                    "reviewed_at": "2026-01-01T00:00:00Z"
                }
            }
        }"#;
        let resp: ApiResponse<Review> = serde_json::from_str(json).unwrap();
        let attrs = &resp.data.attributes;
        assert_eq!(attrs.coverage_score, Some(87.5));
        assert_eq!(attrs.coverage_map.len(), 1);
        assert_eq!(attrs.gaps.len(), 1);
        assert_eq!(attrs.suggestions.len(), 1);
        assert_eq!(attrs.risks.len(), 1);
        assert_eq!(attrs.gaps[0], "Missing edge case for expired tokens");
        assert_eq!(attrs.tech_item_title.as_deref(), Some("JWT service"));
    }

    #[test]
    fn review_attributes_missing_ai_fields_defaults_empty() {
        let json = r#"{
            "data": {
                "type": "review",
                "attributes": {
                    "coverage_score": null,
                    "verdict": null
                }
            }
        }"#;
        let resp: ApiResponse<Review> = serde_json::from_str(json).unwrap();
        let attrs = &resp.data.attributes;
        assert!(attrs.coverage_map.is_empty());
        assert!(attrs.gaps.is_empty());
        assert!(attrs.suggestions.is_empty());
        assert!(attrs.risks.is_empty());
    }

    #[test]
    fn proposal_deserialize() {
        let json = r#"{
            "data": {
                "id": 10,
                "type": "proposal",
                "attributes": {
                    "spec_item_id": 5,
                    "original_description": "User can log in with email.",
                    "proposed_description": "User can log in with email and password. The system validates credentials and returns a JWT.",
                    "rationale": "More detail improves clarity",
                    "status": "pending",
                    "created_at": "2026-03-01T00:00:00Z"
                }
            }
        }"#;
        let resp: ApiResponse<Proposal> = serde_json::from_str(json).unwrap();
        let attrs = &resp.data.attributes;
        assert_eq!(attrs.spec_item_id, 5);
        assert_eq!(attrs.status, "pending");
        assert!(
            attrs
                .proposed_description
                .as_deref()
                .unwrap()
                .contains("JWT")
        );
        assert!(attrs.rationale.is_some());
    }

    #[test]
    fn tech_proposals_deserialize() {
        let json = r#"{
            "data": {
                "functional_item_id": 1,
                "functional_item_permalink": "F-1",
                "proposals": [
                    {
                        "title": "Database schema for users",
                        "description": "Create users table",
                        "type_of": "technical",
                        "rationale": "Required for auth"
                    },
                    {
                        "title": "JWT middleware",
                        "description": null,
                        "type_of": "technical",
                        "rationale": null
                    }
                ]
            }
        }"#;
        let resp: ApiResponse<TechProposals> = serde_json::from_str(json).unwrap();
        let tp = &resp.data;
        assert_eq!(tp.functional_item_id, 1);
        assert_eq!(tp.functional_item_permalink, "F-1");
        assert_eq!(tp.proposals.len(), 2);
        assert_eq!(tp.proposals[0].title, "Database schema for users");
        assert!(tp.proposals[0].rationale.is_some());
        assert!(tp.proposals[1].rationale.is_none());
    }

    #[test]
    fn tech_proposals_empty_proposals_defaults() {
        let json = r#"{
            "data": {
                "functional_item_id": 99,
                "functional_item_permalink": "F-99"
            }
        }"#;
        let resp: ApiResponse<TechProposals> = serde_json::from_str(json).unwrap();
        assert!(resp.data.proposals.is_empty());
    }

    #[test]
    fn usage_filter_query_pairs() {
        let f = UsageFilter {
            year: Some(2026),
            month: Some(3),
            action_type: Some("review".into()),
            page: Some(2),
            per: Some(20),
        };
        let pairs = f.to_query_pairs();
        assert!(pairs.iter().any(|(k, v)| k == "year" && v == "2026"));
        assert!(pairs.iter().any(|(k, v)| k == "month" && v == "3"));
        assert!(
            pairs
                .iter()
                .any(|(k, v)| k == "action_type" && v == "review")
        );
        assert!(pairs.iter().any(|(k, v)| k == "page" && v == "2"));
        assert!(pairs.iter().any(|(k, v)| k == "per" && v == "20"));
    }

    #[test]
    fn item_filter_to_query_pairs_full() {
        let filter = ItemFilter {
            type_of: Some(ItemType::Functional),
            status: Some(ImplementationStatus::InProgress),
            tag: Some("auth".into()),
            q: Some("login".into()),
            has_review: Some(true),
            review_verdict: Some("approved".into()),
            parent_id: Some(42),
            sort: Some("score".into()),
            page: Some(2),
            per: Some(10),
            state: Some("accepted".into()),
            include_deprecated: Some(true),
            release_version: Some("0.1.0".into()),
        };
        let pairs = filter.to_query_pairs();
        assert!(
            pairs
                .iter()
                .any(|(k, v)| k == "type_of" && v == "functional")
        );
        assert!(
            pairs
                .iter()
                .any(|(k, v)| k == "implementation_status" && v == "in_progress")
        );
        assert!(pairs.iter().any(|(k, v)| k == "tag" && v == "auth"));
        assert!(pairs.iter().any(|(k, v)| k == "q" && v == "login"));
        assert!(pairs.iter().any(|(k, v)| k == "has_review" && v == "true"));
        assert!(
            pairs
                .iter()
                .any(|(k, v)| k == "review_verdict" && v == "approved")
        );
        assert!(pairs.iter().any(|(k, v)| k == "parent_id" && v == "42"));
        assert!(pairs.iter().any(|(k, v)| k == "sort" && v == "score"));
        assert!(pairs.iter().any(|(k, v)| k == "page" && v == "2"));
        assert!(pairs.iter().any(|(k, v)| k == "per" && v == "10"));
    }
}
