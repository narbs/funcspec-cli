pub mod client;
pub mod error;
pub mod models;
pub mod pagination;

#[cfg(feature = "blocking")]
pub mod blocking;

pub use client::FuncspecClient;
pub use error::Error;
pub use models::{
    ActionTypeUsage,
    AgentInstructions,
    AuditResult,
    Comment,
    CommentUser,
    CreateItemParams,
    CreateProjectParams,
    CreateRepositoryParams,
    CreateReviewParams,
    CreateSnapshotParams,
    ExportData,
    ImplementationStatus,
    ImportItem,
    ImportPreview,
    ImportPreviewAttributes,
    ImportResult,
    ImportResultAttributes,
    ImportResultItem,
    ItemFilter,
    ItemType,
    Job,
    JobStatus,
    ModelUsage,
    PaginationMeta,
    Project,
    ProjectAttributes,
    // ProjectRepository
    ProjectRepository,
    ProjectRepositoryAttributes,
    ProjectStats,
    Proposal,
    ProposalAttributes,
    Review,
    ReviewAttributes,
    ReviewSummary,
    Snapshot,
    SnapshotAttributes,
    SnapshotDiff,
    SnapshotDiffEdges,
    SnapshotDiffItems,
    SnapshotDiffModified,
    SnapshotDiffSummary,
    SpecItem,
    SpecItemAttributes,
    StatsCoverage,
    StatsRecentActivity,
    StatsReviews,
    StatsSpecItems,
    TechProposal,
    TechProposals,
    UpdateItemParams,
    UpdateProjectParams,
    UpdateRepositoryParams,
    UsageFilter,
    UsageLogEntry,
    UsageStats,
    UserInfo,
};
pub use pagination::{PagedResponse, collect_all_pages, stream_all_pages};
