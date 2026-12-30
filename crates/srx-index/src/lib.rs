#![forbid(unsafe_code)]
#![deny(rust_2018_idioms)]

//! Hybrid SQLite FTS5 + vector RRF search index, `Codemap`, `CodeGraph`, and LRU LSP pool.

pub mod bench;
pub mod datalog;
pub mod embed;
pub mod graph;
pub mod language;
pub mod layout;
pub mod lsp;
pub mod lsp_client;
pub mod lsp_server;
pub mod lsp_worker;
pub mod overlay;
pub mod query;
pub mod scip;
pub mod srs;
pub mod store;
pub mod types;
pub mod vault;

pub use datalog::{
    DatalogClause, DatalogPlan, MAX_DATALOG_BYTES, MAX_DATALOG_JOINS, MAX_DATALOG_RECURSIVE_DEPTH,
    MAX_DATALOG_ROWS, MAX_DATALOG_STRATA, execute_datalog_query, parse_datalog_query,
};
pub use embed::{
    BGE_SMALL_DIM, EmbedError, EmbeddingProvider, MAX_EMBED_INPUT_BYTES, OfflineEmbedder,
    OfflineEmbedderMode,
};
pub use graph::{
    DEFAULT_MAX_UNLINKED_HITS, DEFAULT_MAX_VAULT_FILES, GRAPH_PAGE_MAX_ITEMS, VaultScanSummary,
    compute_vault_id, graph_backlinks, graph_backlinks_paged, graph_neighbors,
    graph_neighbors_paged, graph_page_list, graph_resolve_ref, graph_status, index_vault_file,
    is_marked_vault, reconcile_vault_if_stale, remove_vault_file, scan_vault,
};
pub use language::{
    BUILTIN_LANGUAGES, LanguageConfig, MAX_TOOLCHAIN_MANIFEST_BYTES, ToolchainInfo,
    ToolchainSelector, detect_language, language_by_id,
};
pub use layout::{
    LAYOUT_COORD_MAX_BP, MAX_LAYOUT_EDGES, MAX_LAYOUT_ITERATIONS, MAX_LAYOUT_NODES,
    compute_force_layout,
};
pub use lsp::DefaultLspPool;
pub use lsp_client::{
    InMemoryLspTransport, LspClient, LspCodeAction, LspCodeLens, LspColorInfo, LspCompletionItem,
    LspDiagnostic, LspDiagnosticSeverity, LspDocumentSymbol, LspFoldingRange, LspHierarchyItem,
    LspHover, LspInlayHint, LspLocation, LspMessage, LspPoolSessionTracker, LspPosition, LspRange,
    LspRpcError, LspSemanticTokens, LspServerCapabilities, LspServerSpec, LspSignatureHelp,
    LspSignatureInfo, LspTextEdit, LspTransport, LspWorkspaceEdit, LspWorkspaceSymbol,
    MAX_LSP_COMPLETIONS, MAX_LSP_DIAGNOSTIC_DOCS, MAX_LSP_DIAGNOSTICS_PER_DOC, MAX_LSP_FRAME_BYTES,
    MAX_LSP_HEADER_LINE_BYTES, MAX_LSP_HEADERS, MAX_LSP_SYMBOLS, SandboxedLspTransport,
    StdioLspTransport, classify_lsp_message, decode_lsp_frame, encode_lsp_frame,
};
pub use lsp_server::{LspSurfaceEvent, MAX_LSP_SERVER_DOCS, SharbhLspServer};
pub use overlay::{
    GitignoreMatcher, MAX_ACTIVE_WORKTREES, MAX_GITIGNORE_BYTES, MAX_GITIGNORE_RULES,
    MAX_OVERLAY_FILES_PER_WORKTREE, WorktreeOverlayManager, is_excluded_index_path,
    read_file_skeleton_first,
};
pub use query::{
    MAX_QUERY_BYTES, MAX_QUERY_CLAUSES, MAX_QUERY_ROWS, QUERY_MAX_JOINS, QueryClause, QueryPlan,
    execute_flat_query, execute_flat_query_paged, parse_flat_query,
};
pub use scip::{
    BinaryScipIndex, DEFAULT_REVERSE_MAX_DEPTH, DEFAULT_REVERSE_MAX_NODES,
    DEFAULT_REVERSE_TIMEOUT_MS, ExportSignatureSnapshot, MAX_BINARY_SCIP_BYTES,
    MAX_SCIP_EDGES_PER_FILE, MAX_SCIP_FILE_BYTES, MAX_SCIP_FILES_PER_WORKSPACE,
    MAX_SCIP_SIGNATURE_BYTES, MAX_SCIP_SYMBOLS_PER_FILE, ReverseQueryLimits,
    ReverseReachabilityOutcome, ScipCallEdge, ScipDocument, ScipGraphSummary, ScipSymbolDef,
    ScipSymbolKind, decode_binary_scip_index, diff_peer_worktree_exports, export_signature_hashes,
    extract_scip_document, is_supported_scip_file, is_unsupported_code_file,
    map_index_completeness_to_proto, normalize_signature_span,
    query_reverse_protected_reachability_in_graph, resolve_cross_file_edges,
    scan_workspace_scip_documents,
};
pub use srs::{
    SRS_EASE_DEFAULT_BP, SRS_EASE_MAX_BP, SRS_EASE_MIN_BP, SRS_MAX_DUE_LIST, SRS_MAX_INTERVAL_DAYS,
    Sm2Next, sm2_transition, srs_due_list, srs_due_list_paged, srs_record_review,
    sync_srs_cards_for_vault,
};
pub use store::SqliteSearchIndex;
pub use types::{
    CODE_GRAPH_MAX_INLINE_TOKENS, CanonicalFact, CasSpanStore, CodeGraphQueryKind,
    CodeGraphRequest, CodeGraphResponse, CodemapNode, DEFAULT_LSP_BUDGET_BYTES,
    DEFAULT_MIN_VECTOR_COSINE, GraphCompleteness, INDEX_SCHEMA_VERSION, IndexError, LspPool,
    MAX_CAS_BLOB_BYTES, MAX_GRAPH_TRAVERSAL_NODES, MAX_INDEX_BLOB_BYTES, MAX_LSP_BUDGET_BYTES,
    MAX_LSP_ENTRIES, MAX_SEARCH_LIMIT, RRF_K, SKELETON_LINE_THRESHOLD, SearchHit, SearchIndex,
    SkeletonReadResult, TranscriptImportRecord,
};
pub use vault::{
    AiVaultSearchHit, MAX_VAULT_SNIPPET_BYTES, MAX_VAULT_TURNS_PER_FILE, SUPPORTED_AI_VAULT_CLIS,
    VaultImportResult, parse_external_conversation_bytes, read_safe_external_conversation_file,
    scrub_vault_text, truncate_vault_snippet, validate_external_import_path,
};
