//! Lot FRAME-BLEND (owner request, 2026-12-15): `video.crt_beam`, the Blur Busters CRT beam
//! simulator (Mark Rejhon and Timothy Lottes, MIT, `subframe-bfi/crt-beam-simulator.slangp` of
//! libretro/slang-shaders) after the slang preset in use.
//!
//! On a display that refreshes two times or more a game's frame (120 Hz and above for a 60 Hz
//! game), each frame is drawn over those refreshes as the rolling beam of a tube: the lines
//! light in turn and fade behind, brighter pixels over more refreshes. It cuts the motion blur of
//! a panel and brings its flashes closer to a CRT's (Something Nerdy's dithering, among others).
//! The shader needs to know which refresh of the frame it draws: `RetroArch`'s subframes, which
//! librashader passes as `TotalSubFrames` and `CurrentSubFrame`.
//!
//! Without such a display the setting does nothing: no preset is added and the drawing is the
//! same as without it (the shader would draw the picture as it is anyway).

/// The preset, in the pack.
pub const PRESET: &str = "subframe-bfi/crt-beam-simulator.slangp";

/// The file name that marks the beam simulator in a combination.
pub const FILE_NAME: &str = "crt-beam-simulator.slangp";

/// The refreshes of the display a frame of the game lasts, the beam's subframes: 0 with the
/// setting off, a display below twice the game's rate, or one that is not a whole multiple of it
/// (`display_rate` in Hz, `game_rate` the game's nominal frames a second). At 144 Hz a 60 Hz
/// frame lasts 2 or 3 refreshes in turn, and the beam would start again in the middle of a
/// sweep; `RetroArch` asks for a whole multiple too.
#[must_use]
pub fn subframes(on: bool, display_rate: f64, game_rate: i32) -> u32 {
    if !on || game_rate <= 0 {
        return 0;
    }
    let ratio = display_rate / f64::from(game_rate);
    if ratio < 1.9 || (ratio - ratio.round()).abs() > 0.08 {
        return 0;
    }
    // At most 16, as `RetroArch`'s setting: a 960 Hz display and a 60 Hz game.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // 1.9 to 16.
    let count = ratio.round().min(16.0) as u32;
    count
}

/// `request` with the beam simulator `beam` after its preset, or the beam simulator alone over
/// the picture (in its rectangle of `picture_aspect` when it is seen head on) without one.
#[cfg(feature = "shaders")]
#[must_use]
pub fn with_beam(
    request: Option<zax_platform::slang_chain::ShaderRequest>,
    beam: &std::path::Path,
    picture_aspect: Option<f32>,
    resolution: f32,
) -> zax_platform::slang_chain::ShaderRequest {
    use zax_platform::slang_chain::{ShaderRequest, COMBINATION_SEPARATOR};
    match request {
        Some(mut request) => {
            request.preset = format!(
                "{}{COMBINATION_SEPARATOR}{}",
                request.preset.display(),
                beam.display()
            )
            .into();
            request
        }
        None => ShaderRequest {
            preset: beam.to_path_buf(),
            lines: 0,
            parameters: Vec::new(),
            picture_aspect,
            scene_aspect: None,
            resolution,
            textures: Vec::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_subframes_of_a_display() {
        assert_eq!(subframes(false, 240.0, 60), 0);
        assert_eq!(subframes(true, 60.0, 60), 0);
        assert_eq!(subframes(true, 75.0, 60), 0);
        assert_eq!(subframes(true, 119.88, 60), 2);
        assert_eq!(subframes(true, 144.0, 60), 0);
        assert_eq!(subframes(true, 165.0, 60), 0);
        assert_eq!(subframes(true, 180.0, 60), 3);
        assert_eq!(subframes(true, 240.0, 60), 4);
        assert_eq!(subframes(true, 100.0, 50), 2);
        assert_eq!(subframes(true, 960.0, 60), 16);
    }
}
