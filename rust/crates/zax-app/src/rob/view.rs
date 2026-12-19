//! The robot on the screen (lot ROB), in the interface: the picture `zax_rob_view` draws (the
//! model posed from `zax_nes::rob`, lit, rasterised in software) shown as an image of the
//! interface, and the player's hand, a pointing glove, which puts a fallen gyro or block back.
//! The drawing itself is shared with the libretro core (lot LIBRETRO-PORTABLE L4).

use imgui::{DrawListMut, MouseButton, TextureId, Ui};
use zax_nes::rob::Rob;
use zax_platform::ui_image::{PictureUpdate, UiPicture, FIRST_PICTURE_ID};
pub use zax_rob_view::view::{Panel, RoomOptions, Screen};
use zax_rob_view::view::{HandInput, Shown};

/// The interface texture id of the robot's picture, and of the model compared with it: after
/// the players' sights (`FIRST_PICTURE_ID + 2` to `+ 65`), which they once overlapped.
const SCENE_ID: usize = FIRST_PICTURE_ID + 66;
const COMPARED_ID: usize = FIRST_PICTURE_ID + 67;

/// The view of the robot: its camera, the gyros' drawn turn, the hand (`zax_rob_view`).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RobotView(zax_rob_view::view::RobotView);

impl std::ops::Deref for RobotView {
    type Target = zax_rob_view::view::RobotView;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for RobotView {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl RobotView {
    /// Draws `rob` in `panel`, lets the hand act on it, and returns the pictures the interface
    /// must be given first (the robot's, drawn anew each frame). `seconds` of real time went by.
    pub fn draw(
        &mut self,
        ui: &Ui,
        rob: &mut Rob,
        screen: Screen<'_>,
        panel: Panel,
        seconds: f32,
    ) -> Vec<PictureUpdate> {
        let io = ui.io();
        let scale = io.display_framebuffer_scale[0].max(1.0);
        let drawn = self.0.render(rob, screen, panel, scale, seconds);
        let list = ui.get_background_draw_list();
        let updates = drawn
            .pictures
            .into_iter()
            .map(|(shown, panel, picture)| {
                let id = match shown {
                    Shown::Scene => SCENE_ID,
                    Shown::Compared => COMPARED_ID,
                };
                list.add_image(TextureId::new(id), panel.min, panel.max)
                    .build();
                PictureUpdate {
                    id,
                    picture: Some(UiPicture {
                        width: picture.width,
                        height: picture.height,
                        rgba: picture.rgba,
                    }),
                }
            })
            .collect();
        drop(list);
        let input = HandInput {
            pointer: io.mouse_pos,
            inside: !io.want_capture_mouse,
            pressed: ui.is_mouse_clicked(MouseButton::Left),
            released: ui.is_mouse_released(MouseButton::Left),
        };
        if let Some(shown) = self.0.hand(rob, &drawn.hand, input) {
            ui.set_mouse_cursor(None);
            let list = ui.get_foreground_draw_list();
            let mouse = shown.at;
            if let Some(colour) = shown.holding {
                list.add_circle([mouse[0] + 14.0, mouse[1] + 20.0], 9.0, colour)
                    .filled(true)
                    .build();
                list.add_circle(
                    [mouse[0] + 14.0, mouse[1] + 20.0],
                    9.0,
                    [0.0, 0.0, 0.0, 1.0],
                )
                .build();
            }
            draw_hand(&list, mouse);
        }
        updates
    }
}

/// A pointing white glove, its fingertip at `at`.
fn draw_hand(list: &DrawListMut<'_>, at: [f32; 2]) {
    let white = [0.98, 0.98, 0.96, 1.0];
    let ink = [0.05, 0.05, 0.05, 1.0];
    let p = |x: f32, y: f32| [at[0] + x, at[1] + y];
    for (fill, grow) in [(ink, 1.6), (white, 0.0)] {
        // The index finger, then the palm with the folded fingers, then the thumb and the cuff.
        list.add_rect(p(-3.0 - grow, -grow), p(4.0 + grow, 14.0), fill)
            .filled(true)
            .rounding(3.5 + grow)
            .build();
        list.add_rect(
            p(-4.0 - grow, 9.0 - grow),
            p(15.0 + grow, 25.0 + grow),
            fill,
        )
        .filled(true)
        .rounding(5.0 + grow)
        .build();
        list.add_circle(p(-5.0, 16.0), 4.0 + grow, fill)
            .filled(true)
            .build();
        list.add_rect(
            p(-3.0 - grow, 24.0 - grow),
            p(14.0 + grow, 30.0 + grow),
            fill,
        )
        .filled(true)
        .rounding(2.0)
        .build();
    }
    for x in [4.5, 9.5] {
        list.add_line(p(x, 11.0), p(x, 17.0), ink)
            .thickness(1.2)
            .build();
    }
    list.add_line(p(-3.0, 24.5), p(14.0, 24.5), ink)
        .thickness(1.2)
        .build();
}

