//! Design Mode overlay state (`A`, `G`, and `D` modes, `FF-098`) wrapping `srx_kernel::design`.

use crate::error::DesignError;
pub use srx_kernel::design::overlay::{
    AlignmentGuide, BoxRect, BoxSpacing, DimensionReadout, GuideAxis, MAX_ALIGNMENT_GUIDES,
    MAX_ALIGNMENT_SIBLINGS, MAX_GRID_COLUMNS, OverlayGridConfig, OverlayMode,
};
#[cfg(feature = "webview")]
use srx_webview::{ElementRef, parse_element_handle_index};
use std::collections::BTreeSet;

#[cfg(feature = "webview")]
const MAX_ELEMENT_ROLE_BYTES: usize = 64;
#[cfg(feature = "webview")]
const MAX_ELEMENT_NAME_BYTES: usize = 512;

#[cfg(feature = "webview")]
fn has_unsafe_overlay_chars(s: &str) -> bool {
    s.chars().any(|c| {
        c.is_control()
            || matches!(
                c,
                '\u{00AD}'
                    | '\u{034F}'
                    | '\u{061C}'
                    | '\u{115F}'..='\u{1160}'
                    | '\u{17B4}'..='\u{17B5}'
                    | '\u{180E}'
                    | '\u{200B}'..='\u{200F}'
                    | '\u{2028}'..='\u{202E}'
                    | '\u{2060}'..='\u{206F}'
                    | '\u{3164}'
                    | '\u{FEFF}'
                    | '\u{FFA0}'
                    | '\u{FFF9}'..='\u{FFFB}'
                    | '\u{E0000}'..='\u{E007F}'
            )
    })
}

/// Zero-idle-RSS state machine governing Design Mode overlays and active `@eN` selection.
#[derive(Debug, Clone, Default)]
pub struct DesignOverlayState {
    core: srx_kernel::design::overlay::DesignOverlayState,
    #[cfg(feature = "webview")]
    selected_ref: Option<ElementRef>,
}

impl DesignOverlayState {
    /// Creates a disabled Design Mode state with zero active overlays.
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns whether Design Mode is currently enabled.
    pub fn is_enabled(&self) -> bool {
        self.core.is_enabled()
    }

    /// Enables or disables Design Mode. Disabling clears active modes and selection.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.core.set_enabled(enabled);
        if !enabled {
            #[cfg(feature = "webview")]
            {
                self.selected_ref = None;
            }
        }
    }

    /// Toggles `mode` and auto-enables Design Mode when turning the mode on.
    /// Returns the new active state for `mode`.
    pub fn toggle_mode(&mut self, mode: OverlayMode) -> bool {
        self.core.toggle_mode(mode)
    }

    /// Dispatches an `A`, `G`, or `D` keyboard shortcut and returns the toggled mode if matched.
    pub fn handle_shortcut_key(&mut self, key: char) -> Option<OverlayMode> {
        self.core.handle_shortcut_key(key)
    }

    /// Returns whether `mode` is currently active.
    pub fn is_mode_active(&self, mode: OverlayMode) -> bool {
        self.core.is_mode_active(mode)
    }

    /// Returns the set of active overlay modes.
    pub fn active_modes(&self) -> &BTreeSet<OverlayMode> {
        self.core.active_modes()
    }

    /// Returns the active layout grid configuration.
    pub fn grid_config(&self) -> &OverlayGridConfig {
        self.core.grid_config()
    }

    /// Updates and validates the layout grid configuration.
    pub fn set_grid_config(&mut self, config: OverlayGridConfig) -> Result<(), DesignError> {
        self.core.set_grid_config(config)
    }

    /// Selects a validated `@eN` reference if its `frame_epoch` matches `live_frame_epoch`.
    #[cfg(feature = "webview")]
    pub fn select_element(
        &mut self,
        elem: ElementRef,
        live_frame_epoch: u64,
    ) -> Result<(), DesignError> {
        let _ = parse_element_handle_index(&elem.handle)
            .map_err(|e| DesignError::InvalidElementHandle(e.to_string()))?;
        if elem.role.is_empty()
            || elem.role.len() > MAX_ELEMENT_ROLE_BYTES
            || elem.role.trim() != elem.role
            || has_unsafe_overlay_chars(&elem.role)
            || elem.accessible_name.len() > MAX_ELEMENT_NAME_BYTES
            || has_unsafe_overlay_chars(&elem.accessible_name)
        {
            return Err(DesignError::InvalidOverlayConfig(
                "element role or accessible_name contains invalid characters or exceeds limit"
                    .to_owned(),
            ));
        }
        if elem.frame_epoch != live_frame_epoch {
            return Err(DesignError::StaleElementEpoch {
                expected: live_frame_epoch,
                got: elem.frame_epoch,
            });
        }
        self.core.set_enabled(true);
        self.selected_ref = Some(elem);
        Ok(())
    }

    /// Returns the currently selected `@eN` reference, if any.
    #[cfg(feature = "webview")]
    pub fn selected_element(&self) -> Option<&ElementRef> {
        self.selected_ref.as_ref()
    }

    /// Clears the current element selection without disabling active overlay modes.
    #[cfg(feature = "webview")]
    pub fn clear_selection(&mut self) {
        self.selected_ref = None;
    }

    /// Resets Design Mode back to its disabled zero-overhead default.
    pub fn reset(&mut self) {
        self.core.reset();
        #[cfg(feature = "webview")]
        {
            self.selected_ref = None;
        }
    }

    /// Computes bounded alignment guides when `OverlayMode::Alignment` is active.
    pub fn compute_alignment_guides(
        &self,
        target: &BoxRect,
        siblings: &[BoxRect],
        snap_tolerance_px: f64,
    ) -> Result<Vec<AlignmentGuide>, DesignError> {
        self.core
            .compute_alignment_guides(target, siblings, snap_tolerance_px)
    }

    /// Computes a dimension readout when `OverlayMode::Dimensions` is active.
    pub fn compute_dimension_readout(
        &self,
        rect: &BoxRect,
        padding: &BoxSpacing,
        margin: &BoxSpacing,
    ) -> Result<Option<DimensionReadout>, DesignError> {
        self.core.compute_dimension_readout(rect, padding, margin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "webview")]
    fn elem(handle: &str, epoch: u64) -> ElementRef {
        ElementRef {
            handle: handle.to_owned(),
            frame_epoch: epoch,
            role: "button".to_owned(),
            accessible_name: "Save".to_owned(),
        }
    }

    #[test]
    fn toggles_shortcuts_and_clears_on_disable() {
        let mut state = DesignOverlayState::new();
        assert!(!state.is_enabled());
        assert_eq!(state.handle_shortcut_key('x'), None);

        assert_eq!(state.handle_shortcut_key('a'), Some(OverlayMode::Alignment));
        assert!(state.is_enabled());
        assert!(state.is_mode_active(OverlayMode::Alignment));

        assert_eq!(state.handle_shortcut_key('G'), Some(OverlayMode::Grid));
        assert_eq!(
            state.handle_shortcut_key('d'),
            Some(OverlayMode::Dimensions)
        );
        assert_eq!(state.active_modes().len(), 3);

        assert!(!state.toggle_mode(OverlayMode::Grid));
        assert!(!state.is_mode_active(OverlayMode::Grid));

        state.set_enabled(false);
        assert!(!state.is_enabled());
        assert!(state.active_modes().is_empty());
        #[cfg(feature = "webview")]
        assert!(state.selected_element().is_none());
    }

    #[cfg(feature = "webview")]
    #[test]
    fn validates_element_handle_and_epoch() {
        let mut state = DesignOverlayState::new();
        assert!(matches!(
            state.select_element(elem("bad", 1), 1),
            Err(DesignError::InvalidElementHandle(_))
        ));
        assert!(matches!(
            state.select_element(elem("@e1", 1), 2),
            Err(DesignError::StaleElementEpoch {
                expected: 2,
                got: 1
            })
        ));
        assert!(state.select_element(elem("@e1", 2), 2).is_ok());
        assert_eq!(
            state.selected_element().map(|e| e.handle.as_str()),
            Some("@e1")
        );
    }

    #[test]
    fn computes_alignment_guides_and_dimensions_when_active() -> Result<(), DesignError> {
        let mut state = DesignOverlayState::new();
        let target = BoxRect {
            x: 100.0,
            y: 40.0,
            width: 80.0,
            height: 32.0,
        };
        let sib = BoxRect {
            x: 101.0,
            y: 100.0,
            width: 120.0,
            height: 32.0,
        };
        let pad = BoxSpacing {
            top: 4.0,
            right: 8.0,
            bottom: 4.0,
            left: 8.0,
        };
        let margin = BoxSpacing {
            top: 2.0,
            right: 6.0,
            bottom: 2.0,
            left: 6.0,
        };

        assert!(
            state
                .compute_alignment_guides(&target, &[sib], 2.0)?
                .is_empty()
        );
        assert_eq!(
            state.compute_dimension_readout(&target, &pad, &margin)?,
            None
        );

        let _ = state.toggle_mode(OverlayMode::Alignment);
        let guides = state.compute_alignment_guides(&target, &[sib], 2.0)?;
        assert!(!guides.is_empty());
        assert!(guides.iter().any(|g| g.label == "left"));

        let _ = state.toggle_mode(OverlayMode::Dimensions);
        let readout = state
            .compute_dimension_readout(&target, &pad, &margin)?
            .ok_or_else(|| DesignError::InvalidOverlayConfig("expected readout".to_owned()))?;
        assert!((readout.outer_width - 108.0).abs() < f64::EPSILON);
        assert!((readout.outer_height - 44.0).abs() < f64::EPSILON);
        Ok(())
    }

    #[test]
    fn rejects_invalid_element_metadata_negative_padding_and_bad_siblings() {
        let mut state = DesignOverlayState::new();
        #[cfg(feature = "webview")]
        {
            let bad_role = ElementRef {
                handle: "@e1".to_owned(),
                frame_epoch: 1,
                role: "button\x1b[31m".to_owned(),
                accessible_name: "Save".to_owned(),
            };
            assert!(state.select_element(bad_role, 1).is_err());

            let bad_name = ElementRef {
                handle: "@e1".to_owned(),
                frame_epoch: 1,
                role: "button".to_owned(),
                accessible_name: "Save\u{E0001}".to_owned(),
            };
            assert!(state.select_element(bad_name, 1).is_err());
        }

        let rect = BoxRect {
            x: 0.0,
            y: 0.0,
            width: 10.0,
            height: 10.0,
        };
        let neg_pad = BoxSpacing {
            top: -1.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        };
        let zero = BoxSpacing {
            top: 0.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        };
        let _ = state.toggle_mode(OverlayMode::Dimensions);
        assert!(
            state
                .compute_dimension_readout(&rect, &neg_pad, &zero)
                .is_err()
        );

        let bad_sib = BoxRect {
            x: 0.0,
            y: 0.0,
            width: f64::NAN,
            height: 1.0,
        };
        assert!(
            state
                .compute_alignment_guides(&rect, &[bad_sib], 1.0)
                .is_err()
        );
    }
}
