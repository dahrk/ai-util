//! Names of events emitted across the IPC boundary.
//!
//! A typo'd event name fails silently — the frontend listener simply never
//! fires — so every `emit_to` goes through these constants instead of a
//! string literal. The frontend side of the contract lives in the typed
//! wrappers of `src/lib/tauri.ts`; keep the two in sync.

/// Hotkey capture succeeded — payload is the `Selection`.
pub const SELECTION_CAPTURED: &str = "selection_captured";
/// Capture failed because macOS Accessibility permission is missing.
pub const PERMISSION_REQUIRED: &str = "permission_required";

/// One streamed token — payload `{ token: String }`.
pub const COMPLETION_TOKEN: &str = "completion_token";
/// Fallback engaged — payload `{ from: String, to: String }`. Emitted
/// BEFORE the first token from the new provider (see `llm/gateway.rs`).
pub const PROVIDER_SWITCHED: &str = "provider_switched";
/// Stream finished — payload `{ text: String }` (the full response).
pub const COMPLETION_DONE: &str = "completion_done";
/// Stream failed — payload `CompletionErrorPayload`.
pub const COMPLETION_ERROR: &str = "completion_error";

/// Telemetry timestamps (ms since epoch) for the latency overlay.
pub const TELEMETRY_HOTKEY_RECEIVED: &str = "telemetry_hotkey_received";
pub const TELEMETRY_PANEL_VISIBLE: &str = "telemetry_panel_visible";
pub const TELEMETRY_FIRST_TOKEN: &str = "telemetry_first_token";
pub const TELEMETRY_COMPLETION_DONE: &str = "telemetry_completion_done";
