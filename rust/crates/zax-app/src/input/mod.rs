//! Input actions, bindings and the sampling of the devices (SPEC-08).

pub mod binding_set;
pub mod binding_target;
pub mod control_capture;
pub mod cursor_auto_hide;
pub mod default_bindings;
pub mod desktop_input_source;
pub mod gamepad_assignment;
pub mod gunmote_import;
pub mod hotkey;
pub mod input_action;
pub mod input_bindings;
pub mod input_snapshot;
pub mod key_layout;
pub mod libretro_input_map;
pub mod menu_navigation;
pub mod pad_lights;
pub mod pad_model;
pub mod pad_signature;
pub mod port_notices;
pub mod raw_names;
pub mod press_tracker;
pub mod rebinding_session;
pub mod routing;
pub mod wiimote_pairing;
pub mod wiimote_passthrough;
pub mod zapper;
pub mod zapper_aim;
pub mod zapper_config;

pub use binding_set::BindingSet;
pub use binding_target::{BindingDeviceKind, BindingTarget};
pub use desktop_input_source::{DesktopInputSource, DeviceRefs};
pub use hotkey::{ConsoleShortcut, HotkeyButton, HotkeyStatus, MenuRule};
pub use input_action::InputAction;
pub use input_bindings::InputBindings;
pub use input_snapshot::InputSnapshot;
pub use pad_model::{FaceLayout, PadEvent, PlayerSource};
