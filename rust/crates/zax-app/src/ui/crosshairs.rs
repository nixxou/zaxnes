//! The players' own sights (owner request, 2026-12-05): the PNG files of the `crosshairs` folder
//! of the user data, each one a picture the interface can draw where a Zapper aims and show in
//! the window that chooses one.

use std::path::{Path, PathBuf};

use zax_platform::ui_image::{PictureUpdate, UiPicture, FIRST_PICTURE_ID};

/// The texture id of the first sight; the save state's thumbnail and the bezel come before.
pub const FIRST_CROSSHAIR_ID: usize = FIRST_PICTURE_ID + 2;
/// How many sights the folder may hold: the ids after them are other pictures'.
pub const MOST: usize = 64;
/// The longest side a sight may have, in pixels: larger files are left out.
pub const LARGEST: u32 = 512;

/// The folder of the sights under the user data's `root`.
#[must_use]
pub fn folder(root: &Path) -> PathBuf {
    root.join("crosshairs")
}

/// What the setting `name` of a sight is called for the player: the player's colour (no
/// name), the built-in cross, or the file's name.
#[must_use]
pub fn label(name: &str) -> String {
    if name.is_empty() {
        crate::ui::strings::get("controls.zapper.crosshair.player")
    } else if name == zax_ports::sights::BUILT_IN_CROSS {
        crate::ui::strings::get("controls.zapper.crosshair.default")
    } else {
        name.to_owned()
    }
}

/// One sight of the folder.
#[derive(Debug, Clone, PartialEq)]
pub struct Crosshair {
    /// Its file name, which the settings keep.
    pub name: String,
    /// The texture it is drawn with.
    pub id: usize,
    /// Its size in pixels.
    pub size: [f32; 2],
}

/// The sights read from the folder.
#[derive(Debug, Default)]
pub struct CrosshairStore {
    sights: Vec<Crosshair>,
    updates: Vec<PictureUpdate>,
    scanned: bool,
}

impl CrosshairStore {
    /// Reads the folder once, the first time it is asked.
    pub fn ensure(&mut self, root: &Path) {
        if !self.scanned {
            self.scan(root);
        }
    }

    /// Reads the folder again (made if it is not there): its PNG files, by name. A file that is
    /// not a PNG picture, or is too large, is left out.
    pub fn scan(&mut self, root: &Path) {
        self.scanned = true;
        let folder = folder(root);
        // The players' default sights, written once so that the player can change them.
        zax_ports::sights::install_defaults(&folder);
        let mut files: Vec<PathBuf> = std::fs::read_dir(&folder)
            .map(|entries| {
                entries
                    .flatten()
                    .map(|entry| entry.path())
                    .filter(|path| {
                        path.extension()
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
                    })
                    .collect()
            })
            .unwrap_or_default();
        files.sort();
        let pictures = files.into_iter().filter_map(|path| {
            let name = path.file_name()?.to_string_lossy().into_owned();
            let picture = crate::achievements::decode_png(&std::fs::read(&path).ok()?)?;
            Some((name, picture))
        });
        self.set(pictures.collect());
    }

    /// Takes `pictures` as the sights, in their order.
    fn set(&mut self, pictures: Vec<(String, UiPicture)>) {
        let before = self.sights.len();
        self.sights.clear();
        for (name, picture) in pictures {
            if self.sights.len() == MOST
                || !picture.is_whole()
                || picture.width.max(picture.height) > LARGEST
            {
                continue;
            }
            let id = FIRST_CROSSHAIR_ID + self.sights.len();
            // Sizes up to 512: exact as f32.
            #[allow(clippy::cast_precision_loss)]
            let size = [picture.width as f32, picture.height as f32];
            self.sights.push(Crosshair { name, id, size });
            self.updates.push(PictureUpdate {
                id,
                picture: Some(picture),
            });
        }
        // The textures of the sights that are gone.
        for index in self.sights.len()..before {
            self.updates.push(PictureUpdate {
                id: FIRST_CROSSHAIR_ID + index,
                picture: None,
            });
        }
    }

    /// The sights, by name.
    #[must_use]
    pub fn all(&self) -> &[Crosshair] {
        &self.sights
    }

    /// The sight of the file `name`; none for no name or a file that is gone.
    #[must_use]
    pub fn find(&self, name: &str) -> Option<&Crosshair> {
        if name.is_empty() {
            return None;
        }
        self.sights
            .iter()
            .find(|sight| sight.name.eq_ignore_ascii_case(name))
    }

    /// The sight the setting `name` of the Zapper `slot` (0 the first player's) asks for: no
    /// name is the player's default sight (red, blue: `zax_ports::sights`), the built-in cross
    /// none, as is a file that is gone.
    #[must_use]
    pub fn find_for(&self, name: &str, slot: usize) -> Option<&Crosshair> {
        if name == zax_ports::sights::BUILT_IN_CROSS {
            return None;
        }
        if name.is_empty() {
            return self.find(zax_ports::sights::default_file(slot));
        }
        self.find(name)
    }

    /// The changes of the sights' pictures since the last call.
    pub fn take_updates(&mut self) -> Vec<PictureUpdate> {
        std::mem::take(&mut self.updates)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(side: u32) -> UiPicture {
        UiPicture {
            width: side,
            height: side,
            rgba: vec![255; (side * side * 4) as usize],
        }
    }

    #[test]
    fn the_sights_take_ids_in_order_and_a_sight_that_goes_gives_its_texture_back() {
        let mut store = CrosshairStore::default();
        store.set(vec![
            ("a.png".to_owned(), picture(8)),
            ("huge.png".to_owned(), picture(LARGEST + 1)),
            ("b.png".to_owned(), picture(16)),
        ]);
        let names: Vec<&str> = store
            .all()
            .iter()
            .map(|sight| sight.name.as_str())
            .collect();
        assert_eq!(vec!["a.png", "b.png"], names);
        assert_eq!(
            Some(FIRST_CROSSHAIR_ID + 1),
            store.find("B.PNG").map(|sight| sight.id)
        );
        assert!(store.find("").is_none());
        assert_eq!(2, store.take_updates().len());

        store.set(vec![("b.png".to_owned(), picture(16))]);
        let updates = store.take_updates();
        assert_eq!(2, updates.len());
        assert!(updates[0].picture.is_some());
        assert_eq!(FIRST_CROSSHAIR_ID + 1, updates[1].id);
        assert!(updates[1].picture.is_none());
    }

    #[test]
    fn the_folder_is_made_and_its_png_files_read() {
        let root = std::env::temp_dir().join(format!("zaxnes-crosshairs-{}", std::process::id()));
        let mut store = CrosshairStore::default();
        store.ensure(&root);
        assert!(folder(&root).is_dir());
        // The players' default sights, red then blue, and nothing else yet.
        let names: Vec<&str> = store.all().iter().map(|sight| sight.name.as_str()).collect();
        assert_eq!(vec!["player1.png", "player2.png"], names);
        assert_eq!(Some("player2.png"), store.find_for("", 1).map(|sight| sight.name.as_str()));
        assert!(store.find_for(zax_ports::sights::BUILT_IN_CROSS, 0).is_none());
        // Not a picture: left out without a word.
        let _ = std::fs::write(folder(&root).join("broken.png"), b"not a png");
        let _ = std::fs::write(folder(&root).join("notes.txt"), b"text");
        store.scan(&root);
        assert_eq!(2, store.all().len());
        let _ = std::fs::remove_dir_all(&root);
    }
}
