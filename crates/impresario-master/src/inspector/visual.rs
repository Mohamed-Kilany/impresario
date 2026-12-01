//! Visual fallback for screens with no addressable tree (TASK-INSPECTOR 13.5).
//!
//! The inspector prefers tree-based locators everywhere. When a device returns
//! no addressable nodes (a non-inspectable app, a canvas/game surface, or
//! Flutter with semantics off), the Web UI can turn a screenshot drag into a
//! normalized `region=` locator. This module is the single normalization and
//! explanation path for the UI and MCP. It never selects a region on its own.
//!
//! The locator grammar already carries the normalized rectangle; there is no
//! image/template matcher and no OCR in the repository, so neither a template
//! hash nor a text anchor is invented here. Every region is reported as
//! fragile and the response says whether a tree-based option exists.

use impresario_inspector_core::snapshot::{DegradedReason, Snapshot};
use impresario_locator::{print, Kind, Locator, Region};
use serde_json::{json, Value};

use super::ApiError;

/// Keep printed normalized coordinates short and stable while preserving
/// sub-pixel precision on ordinary screens.
const ROUNDING: f32 = 10_000.0;
/// A drag shorter than this in logical pixels is treated as an accidental tap.
const MIN_REGION_PIXELS: f32 = 2.0;

/// A logical-pixel rectangle that was accepted for visual selection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LogicalRegion {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub clamped: bool,
}

impl LogicalRegion {
    fn width(self) -> f32 {
        self.right - self.left
    }

    fn height(self) -> f32 {
        self.bottom - self.top
    }
}

/// Why a requested rectangle cannot become a `region=` locator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RegionError {
    NoScreen,
    NonFinite,
    TooSmall,
}

impl RegionError {
    fn api_error(self) -> ApiError {
        match self {
            Self::NoScreen => ApiError::new(
                409,
                "NO_SCREEN",
                "the current snapshot has no logical screen size; wait for a frame before selecting a region",
                None,
            ),
            Self::NonFinite => ApiError::new(
                422,
                "VISUAL_REGION_INVALID",
                "region coordinates must be finite numbers of logical pixels",
                None,
            ),
            Self::TooSmall => ApiError::new(
                422,
                "VISUAL_REGION_INVALID",
                "the selected region is empty or smaller than two logical pixels",
                None,
            ),
        }
    }
}

/// Clamp one logical rectangle to the snapshot screen.
pub(crate) fn logical_region(
    snapshot: &Snapshot,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> Result<LogicalRegion, RegionError> {
    let screen_w = snapshot.screen.logical_w;
    let screen_h = snapshot.screen.logical_h;
    if !x.is_finite() || !y.is_finite() || !width.is_finite() || !height.is_finite() {
        return Err(RegionError::NonFinite);
    }
    let right = x + width;
    let bottom = y + height;
    if !right.is_finite() || !bottom.is_finite() {
        return Err(RegionError::NonFinite);
    }
    if screen_w <= 0.0 || screen_h <= 0.0 {
        return Err(RegionError::NoScreen);
    }
    if width <= 0.0 || height <= 0.0 {
        return Err(RegionError::TooSmall);
    }
    let left = x.clamp(0.0, screen_w);
    let top = y.clamp(0.0, screen_h);
    let right = right.clamp(0.0, screen_w);
    let bottom = bottom.clamp(0.0, screen_h);
    if right - left < MIN_REGION_PIXELS || bottom - top < MIN_REGION_PIXELS {
        return Err(RegionError::TooSmall);
    }
    let clamped = x < 0.0 || y < 0.0 || x + width > screen_w || y + height > screen_h;
    Ok(LogicalRegion {
        left,
        top,
        right,
        bottom,
        clamped,
    })
}

/// Normalize a logical rectangle to the 0..=1 `region=` coordinate space.
pub(crate) fn normalized_region(
    snapshot: &Snapshot,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> Result<(LogicalRegion, Region), RegionError> {
    let logical = logical_region(snapshot, x, y, width, height)?;
    let screen_w = snapshot.screen.logical_w;
    let screen_h = snapshot.screen.logical_h;
    let nx = round4(logical.left / screen_w);
    let ny = round4(logical.top / screen_h);
    let right = round4(logical.right / screen_w);
    let bottom = round4(logical.bottom / screen_h);
    let nw = round4(right - nx);
    let nh = round4(bottom - ny);
    if nw <= 0.0 || nh <= 0.0 || nx + nw > 1.0 || ny + nh > 1.0 {
        return Err(RegionError::TooSmall);
    }
    Ok((
        logical,
        Region {
            x: nx,
            y: ny,
            w: nw,
            h: nh,
        },
    ))
}

fn round4(value: f32) -> f32 {
    (value * ROUNDING).round() / ROUNDING
}

/// True when the snapshot still offers a usable tree-based selection surface.
///
/// A `NOT_INSPECTABLE` or `FLUTTER_SEMANTICS_OFF` entry means the tree is known
/// to be unusable even if a few system nodes were returned.
pub(crate) fn tree_available(snapshot: &Snapshot) -> bool {
    if snapshot.degraded.iter().any(|entry| {
        matches!(
            entry.reason,
            DegradedReason::NotInspectable | DegradedReason::FlutterSemanticsOff
        )
    }) {
        return false;
    }
    snapshot
        .nodes
        .iter()
        .any(|node| node.visible_fraction > 0.0 && !node.state.hidden_by_a11y)
}

/// Build the visual-fallback response for one logical rectangle.
pub(crate) fn region_json(
    snapshot: &Snapshot,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) -> Result<Value, ApiError> {
    let (logical, region) =
        normalized_region(snapshot, x, y, width, height).map_err(RegionError::api_error)?;
    let locator = Locator::simple(Kind::Region(region));
    let text = print(&locator);
    let matches = snapshot
        .resolve(&locator)
        .map_or(0, |matches| matches.len());
    let tree = tree_available(snapshot);
    let mut notes = vec!["visual region; always fragile".to_string()];
    if tree {
        notes.push("a tree-based locator exists; prefer it when one is available".to_string());
    } else {
        notes.push("no addressable tree is available; this is the visual fallback".to_string());
    }
    if logical.clamped {
        notes.push("the rectangle was clamped to the screen".to_string());
    }
    if matches == 0 {
        notes.push(
            "no current node overlaps the region; it can still target a canvas or video surface"
                .to_string(),
        );
    } else if matches > 1 {
        notes.push(format!("the region overlaps {matches} visible nodes"));
    }
    Ok(json!({
        "locator": text,
        "region": {
            "x": region.x,
            "y": region.y,
            "w": region.w,
            "h": region.h,
        },
        "pixels": {
            "x": logical.left,
            "y": logical.top,
            "w": logical.width(),
            "h": logical.height(),
        },
        "screen": {
            "logical_w": snapshot.screen.logical_w,
            "logical_h": snapshot.screen.logical_h,
            "pixel_w": snapshot.screen.pixel_w,
            "pixel_h": snapshot.screen.pixel_h,
        },
        "fragile": true,
        "tree_available": tree,
        "clamped": logical.clamped,
        "matches": matches,
        "notes": notes,
        "reason": if tree {
            "explicit visual region; a tree-based locator exists"
        } else {
            "visual fallback; no addressable tree is available"
        },
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use impresario_core::platforms::Platform;
    use impresario_inspector_core::snapshot::{Degraded, ScreenInfo, SnapshotNode};
    use impresario_locator::Rect;

    fn snapshot(nodes: Vec<SnapshotNode>) -> Snapshot {
        Snapshot::new(
            "device",
            "Device",
            Platform::Android,
            ScreenInfo::logical((1000.0, 500.0)),
            nodes,
        )
    }

    fn node(id: u64, x: f32, y: f32, w: f32, h: f32) -> SnapshotNode {
        SnapshotNode::new(
            id,
            0,
            impresario_locator::Role::Button,
            "Button",
            Rect { x, y, w, h },
        )
    }

    #[test]
    fn region_is_normalized_rounded_and_printable() {
        let snapshot = snapshot(vec![node(1, 100.0, 50.0, 200.0, 100.0)]);
        let (logical, region) =
            normalized_region(&snapshot, 100.0, 50.0, 200.0, 100.0).expect("region");
        assert_eq!(region.x, 0.1);
        assert_eq!(region.y, 0.1);
        assert_eq!(region.w, 0.2);
        assert_eq!(region.h, 0.2);
        assert!(!logical.clamped);
        let text = print(&Locator::simple(Kind::Region(region)));
        assert_eq!(text, "region=0.1,0.1,0.2,0.2");
    }

    #[test]
    fn a_region_outside_the_screen_is_clamped() {
        let snapshot = snapshot(Vec::new());
        let (logical, region) =
            normalized_region(&snapshot, -10.0, -5.0, 1200.0, 600.0).expect("region");
        assert!(logical.clamped);
        assert_eq!(logical.left, 0.0);
        assert_eq!(logical.top, 0.0);
        assert_eq!(logical.right, 1000.0);
        assert_eq!(logical.bottom, 500.0);
        assert_eq!(region.x, 0.0);
        assert_eq!(region.y, 0.0);
        assert_eq!(region.w, 1.0);
        assert_eq!(region.h, 1.0);
    }

    #[test]
    fn invalid_rectangles_are_rejected() {
        let snapshot = snapshot(Vec::new());
        assert_eq!(
            normalized_region(&snapshot, f32::NAN, 0.0, 10.0, 10.0).unwrap_err(),
            RegionError::NonFinite
        );
        assert_eq!(
            normalized_region(&snapshot, 0.0, 0.0, 0.0, 10.0).unwrap_err(),
            RegionError::TooSmall
        );
        assert_eq!(
            normalized_region(&snapshot, 1000.0, 10.0, 10.0, 10.0).unwrap_err(),
            RegionError::TooSmall
        );
        let mut no_screen = snapshot;
        no_screen.screen.logical_w = 0.0;
        assert_eq!(
            normalized_region(&no_screen, 0.0, 0.0, 10.0, 10.0).unwrap_err(),
            RegionError::NoScreen
        );
    }

    #[test]
    fn tree_availability_respects_empty_trees_and_degradations() {
        assert!(!tree_available(&snapshot(Vec::new())));
        assert!(!tree_available(&snapshot(vec![node(
            1, 0.0, 0.0, 10.0, 10.0
        )
        .with_visible_fraction(0.0)])));
        assert!(tree_available(&snapshot(vec![node(
            1, 0.0, 0.0, 10.0, 10.0
        )])));
        let mut incomplete = snapshot(vec![node(1, 0.0, 0.0, 10.0, 10.0)]);
        incomplete.degraded.push(Degraded {
            reason: DegradedReason::NotInspectable,
            message: "not inspectable".to_string(),
            node_path: None,
            partial: false,
        });
        assert!(!tree_available(&incomplete));
        let mut flutter_off = snapshot(vec![node(1, 0.0, 0.0, 10.0, 10.0)]);
        flutter_off.degraded.push(Degraded {
            reason: DegradedReason::FlutterSemanticsOff,
            message: "semantics off".to_string(),
            node_path: None,
            partial: false,
        });
        assert!(!tree_available(&flutter_off));
    }

    #[test]
    fn response_explains_fragility_and_overlap() {
        let snapshot = snapshot(vec![node(1, 100.0, 50.0, 200.0, 100.0)]);
        let value = region_json(&snapshot, 100.0, 50.0, 200.0, 100.0).expect("region");
        assert_eq!(value["locator"], "region=0.1,0.1,0.2,0.2");
        assert_eq!(value["fragile"], true);
        assert_eq!(value["tree_available"], true);
        assert_eq!(value["matches"], 1);
        assert!(value["notes"].as_array().is_some_and(|notes| notes
            .iter()
            .any(|note| note.as_str().is_some_and(|text| text.contains("prefer it")))));
    }

    #[test]
    fn fallback_response_marks_no_tree_and_clamping() {
        let snapshot = snapshot(Vec::new());
        let value = region_json(&snapshot, -10.0, -10.0, 2000.0, 1000.0).expect("region");
        assert_eq!(value["locator"], "region=0,0,1,1");
        assert_eq!(value["tree_available"], false);
        assert_eq!(value["clamped"], true);
        assert_eq!(value["matches"], 0);
        assert_eq!(
            value["reason"],
            "visual fallback; no addressable tree is available"
        );
        assert!(value["notes"].as_array().is_some_and(|notes| notes
            .iter()
            .any(|note| note.as_str().is_some_and(|text| text.contains("clamped")))));
    }

    #[test]
    fn region_errors_map_to_structured_api_errors() {
        let snapshot = snapshot(Vec::new());
        let error = region_json(&snapshot, 0.0, 0.0, 0.0, 0.0).expect_err("region");
        assert_eq!(error.status, 422);
        assert_eq!(error.code, "VISUAL_REGION_INVALID");
        assert_eq!(
            error.message,
            "the selected region is empty or smaller than two logical pixels"
        );
    }
}
