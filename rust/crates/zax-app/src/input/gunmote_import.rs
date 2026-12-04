//! The import of a Gunmote setup (lot WIIMOTE, owner request 2026-12-04): Gunmote keeps its
//! settings in `settings.json` and its calibration in `CalibrationData.json`, both next to its
//! program (Gunmote `Properties/Settings.cs` and `Input/WiiProvider/Settings/
//! CalibrationSettings.cs`, read 2026-12-04).
//!
//! - `pointer_4IRMode` (`"none"`, `"square"`, `"diamond"`) gives the emitter layout (`"none"` is
//!   one sensor bar);
//! - the active profile's calibration of the first remote (`Left`, `Top`, `Right`, `Bottom`, 0 to
//!   1 in Gunmote's warped frame) gives the edges of the screen in the emitter frame, which this
//!   import takes to be the same frame as Zaxnes's (emitters at 0 and 1): a guess to check on
//!   hardware. A bar's calibration is not taken (Gunmote's relative frame is not Zaxnes's).

use std::path::Path;

use serde_json::Value;

use super::zapper_aim::REMOTE_POINT_SCALE;
use super::zapper_config::{GunCalibration, IrLayout, ZapperConfig};

/// The settings file.
pub const SETTINGS_FILE: &str = "settings.json";
/// The calibration file.
pub const CALIBRATION_FILE: &str = "CalibrationData.json";

/// What a Gunmote setup gives.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GunmoteSetup {
    /// The emitter layout, when the settings say one.
    pub layout: Option<IrLayout>,
    /// The screen's edges in the emitter frame: left, top, right, bottom.
    pub edges: Option<[f32; 4]>,
}

impl GunmoteSetup {
    /// Whether there is anything to import.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.layout.is_none() && self.edges.is_none()
    }

    /// Gives `config` the layout, and the calibration for a screen `target` (left, top, width,
    /// height, in screen pixels); the calibration is none for a bar or without edges.
    #[must_use]
    pub fn apply(&self, config: &mut ZapperConfig, target: [f32; 4]) -> Option<GunCalibration> {
        if let Some(layout) = self.layout {
            config.ir_layout = layout;
        }
        if config.ir_layout == IrLayout::Bar {
            return None;
        }
        let [left, top, right, bottom] = self.edges?.map(|edge| edge * REMOTE_POINT_SCALE);
        // The corners in the calibration's order: top left, top right, bottom right, bottom left.
        GunCalibration::new(
            [[left, top], [right, top], [right, bottom], [left, bottom]],
            target,
        )
    }
}

/// The layout of Gunmote's `pointer_4IRMode`.
#[must_use]
pub fn layout_of(mode: &str) -> Option<IrLayout> {
    match mode.trim().to_ascii_lowercase().as_str() {
        "none" => Some(IrLayout::Bar),
        "square" => Some(IrLayout::Square),
        "diamond" => Some(IrLayout::Diamond),
        _ => None,
    }
}

/// The setup of the two files' texts (either may be missing or unreadable).
#[must_use]
pub fn parse(settings: Option<&str>, calibration: Option<&str>) -> GunmoteSetup {
    let settings: Option<Value> = settings.and_then(|text| serde_json::from_str(text).ok());
    let calibration: Option<Value> = calibration.and_then(|text| serde_json::from_str(text).ok());
    let mut layout = settings
        .as_ref()
        .and_then(|node| node.get("pointer_4IRMode"))
        .and_then(Value::as_str)
        .and_then(layout_of);
    let profile = calibration.as_ref().and_then(|root| {
        let profiles = root.get("Profiles")?.as_object()?;
        let active = root.get("ActiveProfile").and_then(Value::as_str);
        active
            .and_then(|name| profiles.get(name))
            .or_else(|| profiles.values().next())
    });
    // The profile may say the layout too.
    if layout.is_none() {
        layout = profile
            .and_then(|profile| profile.get("pointer_4IRMode"))
            .and_then(Value::as_str)
            .and_then(layout_of);
    }
    let edges = profile.and_then(|profile| {
        let remote = profile
            .as_object()?
            .values()
            .find(|entry| entry.get("Left").is_some() && entry.get("Top").is_some())?;
        #[allow(clippy::cast_possible_truncation)] // 0 to 1
        let edge = |name: &str| remote.get(name)?.as_f64().map(|value| value as f32);
        let edges = [edge("Left")?, edge("Top")?, edge("Right")?, edge("Bottom")?];
        edges.iter().all(|edge| edge.is_finite()).then_some(edges)
    });
    GunmoteSetup { layout, edges }
}

/// The setup in the Gunmote folder `folder` (the one holding its program), or the folder of the
/// file chosen in it.
#[must_use]
pub fn read(chosen: &Path) -> GunmoteSetup {
    let folder = if chosen.is_dir() {
        chosen
    } else {
        chosen.parent().unwrap_or(chosen)
    };
    let text = |name: &str| std::fs::read_to_string(folder.join(name)).ok();
    parse(
        text(SETTINGS_FILE).as_deref(),
        text(CALIBRATION_FILE).as_deref(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_square_setup_gives_its_layout_and_calibration() {
        let settings = r#"{ "pointer_4IRMode": "square", "pointer_FPS": 200 }"#;
        let calibration = r#"{
            "ActiveProfile": "Living room",
            "Profiles": {
                "Default Profile": { "1": { "Top": 0.0, "Bottom": 1.0, "Left": 0.0, "Right": 1.0 } },
                "Living room": {
                    "pointer_4IRMode": "square",
                    "ABCDEF": { "Top": 0.1, "Bottom": 0.9, "Left": 0.2, "Right": 0.8, "CenterX": 0.5 }
                }
            }
        }"#;
        let setup = parse(Some(settings), Some(calibration));
        assert_eq!(setup.layout, Some(IrLayout::Square));
        assert_eq!(setup.edges, Some([0.2, 0.1, 0.8, 0.9]));
        let mut config = ZapperConfig::default();
        let Some(calibration) = setup.apply(&mut config, [0.0, 0.0, 1000.0, 800.0]) else {
            unreachable!("the edges enclose a rectangle");
        };
        assert_eq!(config.ir_layout, IrLayout::Square);
        // The top-left edge of the screen in the emitter frame lands on the screen's corner.
        let corner = calibration.apply([200.0, 100.0]);
        assert!(corner[0].abs() < 0.5 && corner[1].abs() < 0.5, "{corner:?}");
    }

    #[test]
    fn a_bar_or_broken_files_give_what_they_can() {
        let setup = parse(Some(r#"{ "pointer_4IRMode": "none" }"#), Some("not json"));
        assert_eq!(setup.layout, Some(IrLayout::Bar));
        assert_eq!(setup.edges, None);
        let mut config = ZapperConfig::default();
        assert!(setup.apply(&mut config, [0.0, 0.0, 100.0, 100.0]).is_none());
        assert_eq!(config.ir_layout, IrLayout::Bar);
        assert!(parse(None, None).is_empty());
        assert_eq!(layout_of("Diamond"), Some(IrLayout::Diamond));
        assert_eq!(layout_of("hexagon"), None);
    }
}
