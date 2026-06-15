//! Global hotkey registration.
//!
//! Default: `Cmd+Opt+A` on macOS (`Super+Alt+A` on Windows).
//! Configurable via the settings store; reregistered live via
//! `commands::settings::set_hotkey`.

use std::str::FromStr;

use tauri::{App, AppHandle, Emitter, Manager};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use crate::commands::selection::SelectionError;
use crate::events;
use crate::state::AppState;
use crate::util::{now_ms, PANEL_LABEL};

fn default_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::SUPER | Modifiers::ALT), Code::KeyA)
}

pub fn register_default(app: &App) -> tauri::Result<()> {
    register(app.handle(), default_shortcut())
}

/// Re-register the global shortcut to a new combo. Unregisters everything
/// first so we don't double-fire.
pub fn reregister(app: &AppHandle, shortcut: &str) -> tauri::Result<()> {
    let parsed = Shortcut::from_str(shortcut)
        .map_err(|e| tauri::Error::Anyhow(anyhow::anyhow!("parse shortcut: {e}")))?;

    app.global_shortcut()
        .unregister_all()
        .map_err(|e| tauri::Error::Anyhow(anyhow::anyhow!("unregister: {e}")))?;

    register(app, parsed)
}

fn register(app: &AppHandle, shortcut: Shortcut) -> tauri::Result<()> {
    let handle = app.clone();
    app.global_shortcut()
        .on_shortcut(shortcut, move |_app, _sc, event| {
            if event.state() != ShortcutState::Pressed {
                return;
            }
            on_hotkey(handle.clone());
        })
        .map_err(|e| tauri::Error::Anyhow(anyhow::anyhow!("global shortcut: {e}")))?;

    tracing::info!("registered global shortcut: {shortcut:?}");
    Ok(())
}

fn on_hotkey(app: AppHandle) {
    let _ = app.emit_to(PANEL_LABEL, events::TELEMETRY_HOTKEY_RECEIVED, now_ms());

    if let Some(window) = app.get_webview_window(PANEL_LABEL) {
        match window.is_visible() {
            Ok(true) => {
                if let Err(e) = crate::window::panel::hide_panel(&app) {
                    tracing::warn!("hide_panel failed: {e}");
                }
                return;
            }
            Ok(false) => {}
            Err(e) => tracing::warn!("is_visible failed, assuming hidden: {e}"),
        }
    }

    tauri::async_runtime::spawn(async move {
        let result = tokio::task::spawn_blocking(crate::selection::capture).await;
        match result {
            Ok(Ok(selection)) => {
                {
                    let state = app.state::<AppState>();
                    let mut slot = state.last_selection.lock();
                    *slot = Some(selection.text.clone());
                }
                if let Err(e) = app.emit_to(PANEL_LABEL, events::SELECTION_CAPTURED, &selection) {
                    tracing::warn!("emit selection_captured failed: {e}");
                }
            }
            Ok(Err(SelectionError::PermissionDenied)) => {
                if let Err(e) = app.emit_to(PANEL_LABEL, events::PERMISSION_REQUIRED, &()) {
                    tracing::warn!("emit permission_required failed: {e}");
                }
            }
            Ok(Err(SelectionError::Other { message })) => {
                tracing::warn!("selection capture failed: {message}");
            }
            Err(join_err) => {
                tracing::warn!("selection capture task panicked: {join_err}");
            }
        }

        if let Err(e) = crate::window::panel::show_panel(&app) {
            tracing::warn!("show_panel failed: {e}");
        }
        let _ = app.emit_to(PANEL_LABEL, events::TELEMETRY_PANEL_VISIBLE, now_ms());
    });
}
