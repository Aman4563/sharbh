// @generated from `wit/*.wit` by `codegen.rs`. Do not edit.
// Regenerate: `SRX_WIT_BLESS=1 cargo build -p srx-wit`.

/// Bindings for `sharbh:core@1.0.0`.
pub mod v1 {
    pub const PACKAGE: &str = "sharbh:core@1.0.0";

    /// `sharbh:core/blob-store@1.0.0`
    pub mod blob_store {
        pub const INTERFACE_ID: &str = "sharbh:core/blob-store@1.0.0";
        pub const GET_BLOB: &str = "get-blob";
        pub const PUT_BLOB: &str = "put-blob";

        /// Host implementation of this interface.
        pub trait Host {
            fn get_blob(&mut self, digest: Vec<u8>) -> Result<Vec<u8>, String>;
            fn put_blob(&mut self, bytes: Vec<u8>) -> Result<Vec<u8>, String>;
        }
    }

    /// `sharbh:core/tool-host@1.0.0`
    pub mod tool_host {
        pub const INTERFACE_ID: &str = "sharbh:core/tool-host@1.0.0";
        pub const INVOKE_TOOL: &str = "invoke-tool";

        /// Host implementation of this interface.
        pub trait Host {
            fn invoke_tool(&mut self, tool_name: String, args_json: String) -> Result<String, String>;
        }
    }

    /// `sharbh:core/event-stream@1.0.0`
    pub mod event_stream {
        pub const INTERFACE_ID: &str = "sharbh:core/event-stream@1.0.0";
        pub const EMIT_EVENT: &str = "emit-event";

        /// Host implementation of this interface.
        pub trait Host {
            fn emit_event(&mut self, topic: String, payload_json: String) -> Result<(), String>;
        }
    }

    /// `sharbh:core/codemode@1.0.0`
    pub mod codemode {
        pub const INTERFACE_ID: &str = "sharbh:core/codemode@1.0.0";
        pub const RUN_PLAN: &str = "run-plan";
        pub const RESUME_CHECKPOINT: &str = "resume-checkpoint";

        #[derive(Debug, Clone, PartialEq)]
        pub struct StepOutcome {
            pub step_id: String,
            pub output_json: String,
        }

        /// Host implementation of this interface.
        pub trait Host {
            fn run_plan(&mut self, plan_json: String) -> Result<Vec<StepOutcome>, String>;
            fn resume_checkpoint(&mut self, checkpoint: Vec<u8>, reply_json: String) -> Result<Vec<StepOutcome>, String>;
        }
    }

    pub mod worlds {
        /// `sharbh:core/plugin@1.0.0`
        pub mod plugin {
            pub const WORLD_ID: &str = "sharbh:core/plugin@1.0.0";
            pub const IMPORTS: &[&str] = &[
                "sharbh:core/blob-store@1.0.0",
                "sharbh:core/tool-host@1.0.0",
                "sharbh:core/event-stream@1.0.0",
            ];
            pub const EXPORTS: &[&str] = &[
                "invoke",
            ];
            /// Functions that a guest of this world exports.
            pub trait Guest {
                fn invoke(&mut self, export_name: String, payload: Vec<u8>) -> Result<Vec<u8>, String>;
            }
        }
        /// `sharbh:core/codemode-runner@1.0.0`
        pub mod codemode_runner {
            pub const WORLD_ID: &str = "sharbh:core/codemode-runner@1.0.0";
            pub const IMPORTS: &[&str] = &[
                "sharbh:core/tool-host@1.0.0",
            ];
            pub const EXPORTS: &[&str] = &[
                "sharbh:core/codemode@1.0.0",
            ];
        }
    }
}

/// Bindings for `sharbh:core@2.0.0`.
pub mod v2 {
    pub const PACKAGE: &str = "sharbh:core@2.0.0";

    /// `sharbh:core/cas-store@2.0.0`
    pub mod cas_store {
        pub const INTERFACE_ID: &str = "sharbh:core/cas-store@2.0.0";
        pub const CAS_HANDLE_DIGEST: &str = "digest";
        pub const CAS_HANDLE_BYTE_LEN: &str = "byte-len";
        pub const CAS_HANDLE_READ_CHUNK: &str = "read-chunk";
        pub const OPEN_HANDLE: &str = "open-handle";
        pub const CREATE_HANDLE: &str = "create-handle";

        /// Host implementation of this interface.
        pub trait Host {
            /// Host state behind one `CasHandle` handle.
            type CasHandle;
            fn cas_handle_digest(&mut self, handle: &Self::CasHandle) -> Vec<u8>;
            fn cas_handle_byte_len(&mut self, handle: &Self::CasHandle) -> u64;
            fn cas_handle_read_chunk(&mut self, handle: &Self::CasHandle, offset: u64, max_bytes: u32) -> Result<Vec<u8>, String>;
            fn open_handle(&mut self, digest: Vec<u8>) -> Result<Self::CasHandle, String>;
            fn create_handle(&mut self, bytes: Vec<u8>) -> Result<Self::CasHandle, String>;
        }
    }

    /// `sharbh:core/policy-gate@2.0.0`
    pub mod policy_gate {
        pub const INTERFACE_ID: &str = "sharbh:core/policy-gate@2.0.0";
        pub const CHECK_ACTION: &str = "check-action";

        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum PolicyVerdict {
            Permit,
            RequireApproval,
            RequireDeclassification,
            Forbid,
        }

        /// Host implementation of this interface.
        pub trait Host {
            fn check_action(&mut self, action: String, resource: String) -> Result<PolicyVerdict, String>;
        }
    }

    /// `sharbh:core/ui-slot-host@2.0.0`
    pub mod ui_slot_host {
        pub const INTERFACE_ID: &str = "sharbh:core/ui-slot-host@2.0.0";
        pub const PATCH_SLOT: &str = "patch-slot";

        /// Host implementation of this interface.
        pub trait Host {
            fn patch_slot(&mut self, slot_id: String, tree_json: String) -> Result<(), String>;
        }
    }

    /// `sharbh:core/tool-host@2.0.0`
    pub mod tool_host {
        pub const INTERFACE_ID: &str = "sharbh:core/tool-host@2.0.0";
        pub const INVOKE_TOOL: &str = "invoke-tool";

        /// Host implementation of this interface.
        pub trait Host {
            fn invoke_tool(&mut self, tool_name: String, args_json: String) -> Result<String, String>;
        }
    }

    /// `sharbh:core/event-stream@2.0.0`
    pub mod event_stream {
        pub const INTERFACE_ID: &str = "sharbh:core/event-stream@2.0.0";
        pub const EMIT_EVENT: &str = "emit-event";

        /// Host implementation of this interface.
        pub trait Host {
            fn emit_event(&mut self, topic: String, payload_json: String) -> Result<(), String>;
        }
    }

    /// `sharbh:core/outliner-host@2.0.0`
    pub mod outliner_host {
        pub const INTERFACE_ID: &str = "sharbh:core/outliner-host@2.0.0";
        pub const GET_PAGE: &str = "get-page";
        pub const RUN_QUERY: &str = "run-query";
        pub const PROPOSE_PATCH: &str = "propose-patch";

        /// Host implementation of this interface.
        pub trait Host {
            fn get_page(&mut self, slug: String) -> Result<String, String>;
            fn run_query(&mut self, query_expr: String, limit: u32) -> Result<String, String>;
            fn propose_patch(&mut self, rel_path: String, expected_blake3: Vec<u8>, patch_json: String) -> Result<String, String>;
        }
    }

    /// `sharbh:core/codemode@2.0.0`
    pub mod codemode {
        pub const INTERFACE_ID: &str = "sharbh:core/codemode@2.0.0";
        pub const RUN_PLAN: &str = "run-plan";
        pub const RESUME_CHECKPOINT: &str = "resume-checkpoint";

        #[derive(Debug, Clone, PartialEq)]
        pub struct StepOutcome {
            pub step_id: String,
            pub output_json: String,
        }

        /// Host implementation of this interface.
        pub trait Host {
            fn run_plan(&mut self, plan_json: String) -> Result<Vec<StepOutcome>, String>;
            fn resume_checkpoint(&mut self, checkpoint: Vec<u8>, reply_json: String) -> Result<Vec<StepOutcome>, String>;
        }
    }

    pub mod worlds {
        /// `sharbh:core/ui-slot-provider@2.0.0`
        pub mod ui_slot_provider {
            pub const WORLD_ID: &str = "sharbh:core/ui-slot-provider@2.0.0";
            pub const IMPORTS: &[&str] = &[
                "sharbh:core/cas-store@2.0.0",
                "sharbh:core/policy-gate@2.0.0",
                "sharbh:core/ui-slot-host@2.0.0",
            ];
            pub const EXPORTS: &[&str] = &[
                "render-slot",
            ];
            /// Functions that a guest of this world exports.
            pub trait Guest {
                fn render_slot(&mut self, slot_id: String, state_json: String) -> Result<String, String>;
            }
        }
        /// `sharbh:core/tool-provider@2.0.0`
        pub mod tool_provider {
            pub const WORLD_ID: &str = "sharbh:core/tool-provider@2.0.0";
            pub const IMPORTS: &[&str] = &[
                "sharbh:core/cas-store@2.0.0",
                "sharbh:core/policy-gate@2.0.0",
                "sharbh:core/tool-host@2.0.0",
                "sharbh:core/event-stream@2.0.0",
            ];
            pub const EXPORTS: &[&str] = &[
                "invoke",
            ];
            /// Functions that a guest of this world exports.
            pub trait Guest {
                fn invoke(&mut self, export_name: String, payload: Vec<u8>) -> Result<Vec<u8>, String>;
            }
        }
        /// `sharbh:core/hook-observer@2.0.0`
        pub mod hook_observer {
            pub const WORLD_ID: &str = "sharbh:core/hook-observer@2.0.0";
            pub const IMPORTS: &[&str] = &[
                "sharbh:core/policy-gate@2.0.0",
                "sharbh:core/event-stream@2.0.0",
            ];
            pub const EXPORTS: &[&str] = &[
                "on-event",
            ];
            /// Functions that a guest of this world exports.
            pub trait Guest {
                fn on_event(&mut self, topic: String, payload_json: String) -> Result<String, String>;
            }
        }
        /// `sharbh:core/codemode-runner@2.0.0`
        pub mod codemode_runner {
            pub const WORLD_ID: &str = "sharbh:core/codemode-runner@2.0.0";
            pub const IMPORTS: &[&str] = &[
                "sharbh:core/policy-gate@2.0.0",
                "sharbh:core/tool-host@2.0.0",
            ];
            pub const EXPORTS: &[&str] = &[
                "sharbh:core/codemode@2.0.0",
            ];
        }
        /// `sharbh:core/outliner-extension@2.0.0`
        pub mod outliner_extension {
            pub const WORLD_ID: &str = "sharbh:core/outliner-extension@2.0.0";
            pub const IMPORTS: &[&str] = &[
                "sharbh:core/cas-store@2.0.0",
                "sharbh:core/policy-gate@2.0.0",
                "sharbh:core/outliner-host@2.0.0",
                "sharbh:core/event-stream@2.0.0",
            ];
            pub const EXPORTS: &[&str] = &[
                "on-outliner-command",
            ];
            /// Functions that a guest of this world exports.
            pub trait Guest {
                fn on_outliner_command(&mut self, command: String, payload_json: String) -> Result<String, String>;
            }
        }
    }
}
