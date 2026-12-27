//! Pure `L0` Design Mode overlay state (`A`, `G`, `D`) and workspace-confined Source Map v3 lookup.
//!
//! Keeps `srxd` (`L0`) decoupled from `srx-design` (`L2`).

pub mod error;
pub mod overlay;
pub mod sourcemap;

pub use error::DesignError;
pub use overlay::{
    AlignmentGuide, BoxRect, BoxSpacing, DesignOverlayState, DimensionReadout, GuideAxis,
    MAX_ALIGNMENT_GUIDES, MAX_ALIGNMENT_SIBLINGS, MAX_GRID_COLUMNS, OverlayGridConfig, OverlayMode,
};
pub use sourcemap::{
    MAX_SOURCE_MAP_BYTES, MAX_SOURCE_MAP_JSON_DEPTH, MAX_SOURCE_MAP_LINES,
    MAX_SOURCE_MAP_MAPPINGS_BYTES, MAX_SOURCE_MAP_NAMES, MAX_SOURCE_MAP_SEGMENTS,
    MAX_SOURCE_MAP_SOURCES, MAX_SOURCE_PATH_BYTES, MAX_SOURCE_PATH_DEPTH, RawSourceMapping,
    ResolvedWorkspacePath, SourceMapV3, SourceNavigationTarget, WorkspaceSourceResolver,
};
