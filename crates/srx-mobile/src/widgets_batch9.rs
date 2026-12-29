//! Serializable companion widget snapshots for M3b Batch 9 `srx-kit` models.

use crate::widgets::MobileSurfaceForm;
use serde::{Deserialize, Serialize};
use srx_kit::{
    AvatarBadgeModel, FileDropZoneModel, MarkdownViewerModel, PinCodeInputModel, PresenceStatus,
    SkeletonPlaceholderModel, SkeletonVariant, format_size_bytes,
};

const fn presence_name(status: PresenceStatus) -> &'static str {
    match status {
        PresenceStatus::Online => "online",
        PresenceStatus::Busy => "busy",
        PresenceStatus::Away => "away",
        PresenceStatus::Offline => "offline",
    }
}

const fn skeleton_variant_name(variant: SkeletonVariant) -> &'static str {
    match variant {
        SkeletonVariant::Lines => "lines",
        SkeletonVariant::Card => "card",
        SkeletonVariant::TableRows => "table_rows",
        SkeletonVariant::MediaRow => "media_row",
    }
}

/// Serializable initials avatar snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileAvatarBadgeView {
    pub id: String,
    pub display_name: String,
    pub initials: String,
    pub subtitle: String,
    pub status: String,
    pub status_tag: String,
    pub interactive: bool,
    pub disabled: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileAvatarBadgeView {
    /// Projects an [`AvatarBadgeModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &AvatarBadgeModel,
        form: MobileSurfaceForm,
    ) -> Self {
        Self {
            id: id.into(),
            display_name: model.display_name().to_owned(),
            initials: model.initials().to_owned(),
            subtitle: model.subtitle().to_owned(),
            status: presence_name(model.status()).to_owned(),
            status_tag: model.status().tag().to_owned(),
            interactive: model.is_interactive() && !form.is_read_only(),
            disabled: model.is_disabled(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// Serializable masked PIN/OTP snapshot (never includes raw digits).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobilePinCodeInputView {
    pub id: String,
    pub label: String,
    pub length: usize,
    pub filled_count: usize,
    pub masked: bool,
    pub formatted_cells: String,
    pub disabled: bool,
    pub invalid: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobilePinCodeInputView {
    /// Projects a [`PinCodeInputModel`] onto a companion snapshot without plaintext digits.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &PinCodeInputModel,
        form: MobileSurfaceForm,
    ) -> Self {
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            length: model.length(),
            filled_count: model.filled_count(),
            masked: model.is_masked(),
            formatted_cells: model.format_cells(),
            disabled: model.is_disabled() || form.is_read_only(),
            invalid: model.is_invalid(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// Serializable non-animated loading skeleton snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileSkeletonPlaceholderView {
    pub id: String,
    pub label: String,
    pub variant: String,
    pub rows: usize,
    pub active: bool,
    pub row_widths_bps: Vec<u16>,
    pub read_only: bool,
}

impl MobileSkeletonPlaceholderView {
    /// Projects a [`SkeletonPlaceholderModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &SkeletonPlaceholderModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let row_widths_bps = if model.is_active() {
            (0..model.rows())
                .map(SkeletonPlaceholderModel::row_width_bps)
                .collect()
        } else {
            Vec::new()
        };
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            variant: skeleton_variant_name(model.variant()).to_owned(),
            rows: model.rows(),
            active: model.is_active(),
            row_widths_bps,
            read_only: form.is_read_only(),
        }
    }
}

/// One validated file entry inside [`MobileFileDropZoneView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileDroppedFileView {
    pub id: u64,
    pub name: String,
    pub size_bytes: u64,
    pub size_display: String,
}

/// Serializable file drop zone snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileFileDropZoneView {
    pub id: String,
    pub label: String,
    pub allowed_extensions: Vec<String>,
    pub files: Vec<MobileDroppedFileView>,
    pub disabled: bool,
    pub read_only: bool,
    pub min_target_pt: u16,
}

impl MobileFileDropZoneView {
    /// Projects a [`FileDropZoneModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &FileDropZoneModel,
        form: MobileSurfaceForm,
    ) -> Self {
        let files = model
            .files()
            .iter()
            .map(|f| MobileDroppedFileView {
                id: f.id,
                name: f.name.clone(),
                size_bytes: f.size_bytes,
                size_display: format_size_bytes(f.size_bytes),
            })
            .collect();
        Self {
            id: id.into(),
            label: model.label().to_owned(),
            allowed_extensions: model.allowed_extensions().to_vec(),
            files,
            disabled: model.is_disabled() || form.is_read_only(),
            read_only: form.is_read_only(),
            min_target_pt: form.min_target_pt(),
        }
    }
}

/// One formatted row inside [`MobileMarkdownViewerView`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileMarkdownLineView {
    pub kind: String,
    pub text: String,
    pub row_text: String,
}

/// Serializable bounded markdown viewer snapshot.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MobileMarkdownViewerView {
    pub id: String,
    pub title: String,
    pub total_lines: usize,
    pub lines: Vec<MobileMarkdownLineView>,
    pub read_only: bool,
}

impl MobileMarkdownViewerView {
    /// Projects a [`MarkdownViewerModel`] onto a companion snapshot.
    #[must_use]
    pub fn from_model(
        id: impl Into<String>,
        model: &MarkdownViewerModel,
        max_rows: usize,
        form: MobileSurfaceForm,
    ) -> Self {
        let lines = model
            .visible_lines(max_rows)
            .iter()
            .map(|row| MobileMarkdownLineView {
                kind: format!("{:?}", row.kind),
                text: row.text.clone(),
                row_text: row.format_row(),
            })
            .collect();
        Self {
            id: id.into(),
            title: model.title().to_owned(),
            total_lines: model.lines().len(),
            lines,
            read_only: form.is_read_only(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch9_snapshots_serialize_mask_pin_and_enforce_targets() {
        let phone = MobileSurfaceForm::Phone;
        let tv = MobileSurfaceForm::Tv10ft;

        let avatar =
            AvatarBadgeModel::new(1, "Ada Lovelace", PresenceStatus::Online).with_interactive(true);
        let av_phone = MobileAvatarBadgeView::from_model("av", &avatar, phone);
        let av_tv = MobileAvatarBadgeView::from_model("av", &avatar, tv);
        assert_eq!(av_phone.min_target_pt, 44);
        assert!(av_phone.interactive);
        assert!(!av_tv.interactive);
        assert_eq!(av_tv.min_target_pt, 64);

        let mut pin = PinCodeInputModel::new(2, "PIN", 6).with_masked(true);
        assert!(pin.push_char('5'));
        assert!(pin.push_char('2'));
        let pin_view = MobilePinCodeInputView::from_model("pin", &pin, phone);
        assert!(pin_view.formatted_cells.contains("[*] [*]"));
        assert!(!pin_view.formatted_cells.contains('5'));
        assert!(!pin_view.formatted_cells.contains('2'));

        let mut skel = SkeletonPlaceholderModel::new(3, "Loading", SkeletonVariant::Lines, 2);
        let sk_active = MobileSkeletonPlaceholderView::from_model("sk", &skel, phone);
        assert_eq!(sk_active.row_widths_bps.len(), 2);
        skel.set_active(false);
        let sk_idle = MobileSkeletonPlaceholderView::from_model("sk", &skel, phone);
        assert!(sk_idle.row_widths_bps.is_empty());

        let mut drop_zone =
            FileDropZoneModel::new(4, "Attachments").with_allowed_extensions(["md"]);
        assert!(drop_zone.try_add_file(1, "doc.md", 1024).is_ok());
        let dz_view = MobileFileDropZoneView::from_model("dz", &drop_zone, tv);
        assert!(dz_view.disabled);
        assert_eq!(dz_view.files[0].size_display, "1 KB");

        let md = MarkdownViewerModel::new(5, "Notes", "# Title\n- point\n> quote");
        let md_view = MobileMarkdownViewerView::from_model("md", &md, 2, phone);
        assert_eq!(md_view.total_lines, 3);
        assert_eq!(md_view.lines.len(), 2);

        for res in [
            serde_json::to_string(&av_phone),
            serde_json::to_string(&pin_view),
            serde_json::to_string(&sk_active),
            serde_json::to_string(&dz_view),
            serde_json::to_string(&md_view),
        ] {
            match res {
                Ok(json) => {
                    assert!(!json.is_empty());
                    assert!(!json.contains("\"52\""));
                }
                Err(e) => panic!("serialize failed: {e}"),
            }
        }
    }
}
