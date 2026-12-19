//! A Zapper aimed with a stick (lot CONTROLLER P2; LIBRETRO-PORTABLE L1): the stick's dead zone,
//! its round travel stretched onto the square of the picture, and the sight a stick moves. The
//! application (`zax-app/src/input/zapper_aim.rs`) and the libretro core aim through these.

/// The stick with its dead zone taken out: nothing inside it, then the rest stretched back to
/// the full range, the direction kept.
#[must_use]
pub fn dead_zone(stick: [f32; 2], zone: f32) -> [f32; 2] {
    let length = stick[0].hypot(stick[1]);
    let zone = zone.clamp(0.0, 0.95);
    if length <= zone || length <= f32::EPSILON {
        return [0.0, 0.0];
    }
    let scaled = ((length - zone) / (1.0 - zone)).min(1.0);
    [stick[0] / length * scaled, stick[1] / length * scaled]
}

/// The travel of a stick, which is round, stretched onto the square of the zone: held all the
/// way in a diagonal it reaches the corner, where its two axes only read 0.7 each. A stick
/// whose travel is already square stays within the zone.
#[must_use]
pub fn square_travel(stick: [f32; 2]) -> [f32; 2] {
    let length = stick[0].hypot(stick[1]);
    let longest = stick[0].abs().max(stick[1].abs());
    if length <= f32::EPSILON || longest <= f32::EPSILON {
        return [0.0, 0.0];
    }
    let stretch = length / longest;
    [
        (stick[0] * stretch).clamp(-1.0, 1.0),
        (stick[1] * stretch).clamp(-1.0, 1.0),
    ]
}

/// How a stick aims.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StickAim {
    /// The stick's position is the aim: at rest the middle of the picture.
    Absolute,
    /// The stick moves a sight, which stays where it was left.
    Relative,
}

/// Where the sight of a stick is after one frame of `seconds`, 0 to 1 across and down the
/// picture, from `sight` (the sight before, kept by the caller for the relative aim). `stick`
/// is read with its dead zone already out ([`dead_zone`]); `speed` is the heights of the picture
/// the relative sight crosses in a second with the stick held all the way, `aspect` the
/// picture's height over its width, so that the sight goes the same distance both ways.
#[must_use]
pub fn stick_sight(
    aim: StickAim,
    sight: [f32; 2],
    stick: [f32; 2],
    speed: f32,
    seconds: f32,
    aspect: f32,
) -> [f32; 2] {
    match aim {
        StickAim::Relative => {
            let step = speed * seconds.clamp(0.0, 0.1);
            let aspect = aspect.max(0.01);
            [
                (sight[0] + stick[0] * step * aspect).clamp(0.0, 1.0),
                (sight[1] + stick[1] * step).clamp(0.0, 1.0),
            ]
        }
        StickAim::Absolute => {
            let [x, y] = square_travel(stick);
            [0.5 + x * 0.5, 0.5 + y * 0.5]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dead_zone_cuts_the_centre_and_keeps_the_edge() {
        assert_eq!([0.0, 0.0], dead_zone([0.1, 0.05], 0.15));
        let [x, y] = dead_zone([1.0, 0.0], 0.15);
        assert!((x - 1.0).abs() < 1e-6 && y.abs() < 1e-6);
    }

    #[test]
    fn an_absolute_stick_is_the_aim_and_a_relative_one_moves_the_sight() {
        let rest = stick_sight(StickAim::Absolute, [0.9, 0.9], [0.0, 0.0], 1.0, 0.016, 0.75);
        assert_eq!([0.5, 0.5], rest);
        let corner = stick_sight(
            StickAim::Absolute,
            [0.5, 0.5],
            [0.707, 0.707],
            1.0,
            0.016,
            0.75,
        );
        assert!((corner[0] - 1.0).abs() < 1e-3 && (corner[1] - 1.0).abs() < 1e-3);
        // Relative: a second held down crosses one height; the sight stays where it was left.
        let mut sight = [0.5, 0.0];
        for _ in 0..10 {
            sight = stick_sight(StickAim::Relative, sight, [0.0, 1.0], 1.0, 0.05, 0.75);
        }
        assert!((sight[1] - 0.5).abs() < 1e-4 && (sight[0] - 0.5).abs() < 1e-6);
        let kept = stick_sight(StickAim::Relative, sight, [0.0, 0.0], 1.0, 0.05, 0.75);
        assert_eq!(sight, kept);
        // Across, the step is scaled by the aspect: the same distance on screen.
        let across = stick_sight(StickAim::Relative, [0.0, 0.0], [1.0, 0.0], 1.0, 0.1, 0.75);
        assert!((across[0] - 0.075).abs() < 1e-6);
    }
}
