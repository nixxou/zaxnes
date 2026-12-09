//! Lot MIC: the microphone of the Famicom's second controller (nesdev, "Standard controller":
//! D2 of `$4016`). What it hears comes from several sources (owner request): a held action
//! (L3, the M key), a breath asked for in the in-game menu, a shake of the pad, a real
//! microphone; the application gives their sum to the core each displayed frame.

/// The games that read the microphone, by the game database's name of the game, normalised
/// ([`zax_gamedb::normalise`]): the list of nesdev's "Microphone games" page
/// (`User:TakuikaNinja/Microphone_games`, read 2026-12-09) found in the database. A Western
/// release is kept with its Japanese one: the database names both one game, and the bit is the
/// same on a NES whose game still reads it.
const DATABASE_GAMES: [&str; 30] = [
    "atlantisnonazo",
    "bakushoujinseigekijou",
    "bakushoujinseigekijou2",
    "battlestadiumsenbatsuproyakyuu",
    "bokosukawars",
    "doraemon",
    "dragonball3gokuuden",
    "familybasic",
    "familybasicv3",
    "galaxian",
    "gamblerjikochuushinha2",
    "ganbaregoemon2",
    "golgo13topsecretepisode",
    "hokutonoken",
    "kamenriderclub",
    "kidnikiradicalninja",
    "legendofzeldathe",
    "littleninjabrothers",
    "nagagutsuohaitanekosekaiisshuu80nichidaibouken",
    "nangokushireispyvsspy",
    "pussnbootsperosgreatadventure",
    "raidonbungelingbay",
    "sdgundamgaidenknightgundammonogatari",
    "starluster",
    "starsoldier",
    "superdodgeball",
    "tagteamwrestling",
    "takeshinochousenjou",
    "tashiromasashinoprincessgaippai",
    "zombiehunter",
];

/// The games of that page the database does not hold (disk images among them), by the start
/// of their file's name, normalised.
const NAMED_GAMES: [&str; 7] = [
    "zeldanodensetsu",
    "hikarishinwa",
    "palutenanokagami",
    "appletownmonogatari",
    "hanjukueiyuu",
    "kietaprincess",
    "risanoyouseidensetsu",
];

/// Whether the game of `image`, a file named `name`, reads the microphone: its database game
/// is one of the page's, or its file's name starts as one of the others does.
#[must_use]
pub fn uses_microphone(image: &[u8], name: &str) -> bool {
    let crc = zax_nes::builtin_patches::data_crc(image);
    if let Some(rom) = zax_gamedb::rom(crc) {
        return DATABASE_GAMES.contains(&zax_gamedb::normalise(rom.game).as_str());
    }
    named(name)
}

/// Whether a file named `name` (its folder and its tags left out) is one of [`NAMED_GAMES`].
fn named(name: &str) -> bool {
    let file = name.rsplit(['/', '\\']).next().unwrap_or(name);
    let title = file.split(['(', '[']).next().unwrap_or(file);
    let title = zax_gamedb::normalise(title);
    NAMED_GAMES.iter().any(|start| title.starts_with(start))
}

/// How long a breath asked for in the in-game menu lasts, in seconds: long enough for the games
/// that want a sustained one (a pinwheel to spin, a karaoke line).
pub const BREATH_SECONDS: f32 = 1.5;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_disk_images_outside_the_database_are_found_by_their_name() {
        assert!(named("G:/fds/Zelda no Densetsu - The Hyrule Fantasy (Japan).fds"));
        assert!(named("Hikari Shinwa - Palutena no Kagami (Japan) [b].fds"));
        assert!(!named("Super Mario Bros. (World).nes"));
    }

    #[test]
    fn every_listed_game_of_the_database_is_in_it() {
        for name in DATABASE_GAMES {
            assert!(
                zax_gamedb::roms()
                    .iter()
                    .any(|rom| zax_gamedb::normalise(rom.game) == name),
                "{name} is not a game of the database"
            );
        }
    }
}
