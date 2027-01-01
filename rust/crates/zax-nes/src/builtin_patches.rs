//! Patches built into the emulator and applied in memory to the ROMs they were made for.
//!
//! A known ROM is recognised by the CRC-32 of its data without the iNES header (the header of
//! one dump differs from another's), or by the signatures of a hack pack, then patched; the
//! player's header is kept. Every patch is now a hack pack (`crate::hack_pack`): the hack's hooks,
//! each with the game's bytes it replaces, and its code for the extension's memory. The patches
//! carry the hacks' own bytes only. A ROM nothing matches is loaded as it is. A BPS patch is
//! still applied if one is listed (`apply_bps_checked`); the BPS of each converted hack stays in
//! `patches/` to compare.
//!
//! | ROM | Patch | Source |
//! |---|---|---|
//! | Zelda II - The Adventure of Link (USA) | widescreen (see `docs/WIDESCREEN-EXTENSION.md`) | a hack pack (`crate::hack_pack`): the code in the extension's memory, the hooks checked and applied by the core, the ROM keeping its size; written in a fork of the FiendsOfTheElements Zelda II disassembly (`z2wide`), moved out of the game by `z2pack` |
//! | Zelda II - The Adventure of Link (Europe), its Rev 1 and its Rev 2 | widescreen, the USA hack built for each European build's code | hack packs of the PAL builds (`crate::hack_pack`), from the same source with the game's moved addresses (`z2pack`, `tools/build.py`); one for Europe and its Rev 1, one for the Rev 2 |
//! | Mega Man 2 (USA) | widescreen objects (the margin decoder draws the background) | a hack pack (`crate::hack_pack`): the code in the extension's memory, the hooks checked and applied by the core, the ROM keeping its size; "Invincible" a component of its own, with or without the widescreen (`mm2wide`, `tools/build.py --pack`) |
//! | Mega Man 2 (Europe), Rockman 2 (Japan) | the same | the USA hack's pack built from the European ROM (PAL) and for the Japanese code (`mm2wide`, `tools/build.py --pack`), in the execution zone |
//! | Super Mario Bros. (World), and (Europe) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in three groups (the sprites, the enemies in the margins, the level select), the ROM keeping its size; the European one PAL with an NTSC twin; "Invincible" a component of its own, with or without the advanced mode (`smb1wide`, `tools/build.py --pack`) |
//! | Ninja Gaiden III - The Ancient Ship of Doom (USA), and Ninja Ryuuken Den III (Japan) | widescreen objects, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the objects in the margins; the enemy list's, with the second list's objects shown before they are made), the ROM keeping its size (`ng3wide`, `tools/build.py --pack`) |
//! | Batman - The Video Game (USA), (Europe), and Batman (Japan) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins), the ROM keeping its size; the European one the same for PAL, the Japanese one (Sunsoft FME-7) built for its main loop; the aids (invincible, level select, smooth scrolling) components of their own (`batmanwide`, `tools/build.py --pack`) |
//! | Shadow of the Ninja (USA), Yami no Shigotonin Kage (Japan) and Blue Shadow (Europe) | widescreen enemies and objects, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in groups (the sprites, the enemies and the objects in the margins, the ninjas' attacks), "Invincible" and the smooth scrolling components of their own, the ROM keeping its size; the Japanese and European ones built for their code, the European one PAL (`shadowoftheninjawide`, `tools/build.py --pack`) |
//! | Super Mario Bros. 3 (USA) (Rev 1), (Japan), its Rev 1, and (Europe) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in three groups (the objects' sprites, the enemies in the margins, Mario in the margins), the ROM keeping its size; a pack per build whose code moved, the European one PAL with an NTSC twin; the level select and "Invincible" components of their own, without code (`smb3wide`, `tools/build.py --pack`) |
//! | Castlevania (USA), and its Rev 1 | widescreen objects and enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the extension's execution zone at `$2000` (`boot_zone`), the hooks checked and applied by the core, the ROM keeping its size; "Invincible" a component of its own, with or without the advanced mode; one source for both builds (`cvwide`, `tools/build.py --pack`) |
//! | Castlevania (Europe) | the same, PAL | the USA hack's pack built for the European code (`cvwide`, `tools/build.py --pack`), in the execution zone |
//! | Akumajou Dracula (Japan) | the same | the USA hack's pack built for the Japanese code (`cvwide`, `tools/build.py --pack`), in the execution zone |
//! | Adventure Island (USA), Classic (Europe), Takahashi Meijin no Bouken-jima (Japan) and Kiddy Sun in Fantasia (Asia) | widescreen sprites and objects, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in groups (the sprites, the ghosts and the objects alive in the margins, the previews, the three aids: level select, invincible, smooth scrolling), the ROM keeping its size; the European one the same for PAL, the Japanese one built for its code, the Asian one the Japanese one but for its NMI's place, without the level selector (`aiwide`, `tools/build.py --pack`) |
//! | Excitebike (Japan, USA), and (Europe) | widescreen riders, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the settings; the riders in the margins, made and removed at the wide edges, asleep past the game's places), the smooth scrolling a component of its own, the ROM keeping its size; the European one the same for PAL (`excitebikewide`, `tools/build.py --pack`) |
//! | Final Fantasy (USA), and (Japan) | widescreen people and vehicles, advanced mode (the margin decoder alone draws the background); the smooth scrolling's camera report (aid) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the people and vehicles), the ROM keeping its size; the Japanese one for its code, which its Rev 1 takes (`ff1wide`, `tools/build.py --pack`) |
//! | Metal Force (Korea) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies), the ROM keeping its size; "Invincible" a component of its own, with or without the advanced mode (`metalforcewide`, `tools/build.py --pack`) |
//! | Blaster Master (USA), (Europe) and Chou-Wakusei Senki MetaFight (Japan) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in groups (the sprites, the enemies, the two aids), the ROM keeping its size; the Japanese and European ones built for their code, without the level selector, the European one PAL with an NTSC twin (`blastermasterwide`, `tools/build.py --pack`) |
//! | DuckTales 2 (USA), (Europe), (France), (Germany) and (Japan) | widescreen enemies, advanced mode (the margin decoder alone draws the background, read from the level's layout in PRG-ROM) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in groups (the sprites, the enemies in the margins, the edge flyers), the ROM keeping its size; "Smooth scrolling" and "Invincible" components of their own; the earlier builds (10 object slots) their own packs, the European ones PAL (`ducktales2wide`, `tools/build.py --pack`) |
//! | Journey to Silius (USA) | widescreen enemies, shots and spawns, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), the hooks checked and applied by the core (the objects' places and sprites, the enemies of the margins, the spawn lists, the collisions in 16 bits), "Invincible" and the smooth scrolling components of their own, the ROM keeping its size (`journeytosiliuswide`, `tools/build.py --pack`) |
//! | Journey to Silius (Europe), and Raf World (Japan) | the same | the USA hack's pack built for the European code (`-D EUROPE`, PAL) and from the Japanese ROM (the USA's code at the USA's places) (`journeytosiliuswide`, `tools/build.py --pack`) |
//! | Metroid (USA), and (Europe) | widescreen enemies, doors and items, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in groups (the sprites, the enemies, the doors and items, the previews, the two aids), the ROM keeping its size; the European one the same for PAL (`metroidwide`, `tools/build.py --pack`) |
//! | Mega Man 4 (USA), its Rev 1, and (Europe) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins), the ROM keeping its size; one pack for both USA builds and Rockman 4 (Japan), the same built from the European ROM, PAL; "Invincible" a component of its own, with or without the advanced mode (`mm4wide`, `tools/build.py --pack`) |
//! | Mega Man 5 (USA), and (Europe) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins), the ROM keeping its size; Rockman 5 (Japan) by its signatures, the European build's own pack, PAL; "Invincible" a component of its own, with or without the advanced mode (`mm5wide`, `tools/build.py --pack`) |
//! | Mega Man 6 (USA), and Rockman 6 (Japan) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins), the ROM keeping its size; the Japanese build's own pack; "Invincible" a component of its own, with or without the advanced mode (`mm6wide`, `tools/build.py --pack`) |
//! | Mega Man 3 (USA), Rockman 3 (Japan), (Europe) and its Rev 1 | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins), the ROM keeping its size; a pack per build, the European ones PAL with NTSC twins; "Invincible" a component of its own, with or without the advanced mode (`mm3wide`, `tools/build.py --pack`) |
//! | Chip 'n Dale Rescue Rangers (USA), and (Europe) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins), the ROM keeping its size; "Invincible" and "Smooth scrolling" components of their own, with or without the advanced mode; Chip to Dale no Daisakusen (Japan) and the Disney Afternoon Collection's ROM by its signatures, the European build's own pack, PAL (`chipndalewide`, `tools/build.py --pack`) |
//! | Mega Man (USA), and (Europe) | widescreen enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins), the ROM keeping its size; Rockman (Japan) and the conversions by its signatures; the European build's pack, PAL, and the same as NTSC; "Invincible" a component of its own, with or without the advanced mode (`mm1wide`, `tools/build.py --pack`) |
//! | DuckTales (USA), (Europe), and Wanpaku Duck Yume Bouken (Japan) | widescreen objects, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the objects in the margins), the ROM keeping its size; the European build's pack, PAL, and the same as NTSC; the Japanese build's own; the USA translations and The Disney Afternoon Collection's build by the USA pack's signatures; "Invincible" and the smooth scrolling components of their own, with or without the advanced mode (`ducktaleswide`, `tools/build.py --pack`) |
//! | Ghosts'n Goblins (USA), Ghost'n Goblins (Europe) and Makaimura (Japan) | widescreen objects and enemies, advanced mode (the margin decoder alone draws the background) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins), the ROM keeping its size; the European and Japanese builds' own packs (their places found by the bytes around them), the European one PAL with an NTSC twin; "Invincible" and "Smooth scrolling" components of their own (`ghostsngoblinswide`, `tools/build.py --pack`) |
//! | Faxanadu (USA), (Europe) and (Japan) | testing aids only (the margin decoder alone widens the game) | a hack pack (`crate::hack_pack`) of three components: "Invincible" (the routine taking the HP returns at once), the level select (a new game starts at the temple the buttons held at START pick, with a rank and an outfit made for that town) and "Infinite money" (the shops always find gold enough, the purse full); (USA) two more, "Smooth scrolling" (the camera reported at the frame's wait) and "No slowdown" (255 lines of overclock); their code in the zone fantôme, the ROM keeping its size; (USA) Rev 1 and the translations by the (USA) pack's signatures, the European and Japanese builds' own packs, the European one PAL with an NTSC twin (`faxanaduwide`, `tools/build_pack.py`) |
//! | JRA-PAT (Japan) | English translation (Famicom Network System) | a hack pack (`crate::hack_pack`) of one component, "English translation" (on by default): the PRG-ROM bytes the translation changes, checked and applied by the core, taken off when the option is off; no code; the cartridge packaged with the kanji ROM by its signatures (`jrapaten`, `tools/build.py --pack`) |
//! | Contra (USA), and Probotector (Europe) | widescreen enemies and shots, the margins' background decoded from the level's screens (`wide_decode/contra.rs`) | a hack pack (`crate::hack_pack`): the code in the zone fantôme (widescreen MMC5), hooks checked and applied by the core in two groups (the sprites, the enemies in the margins: their 16-bit x, the level's list read ahead, the soldiers at the wide edges, the players' shots), the ROM keeping its size; the World re-releases by its signatures; the European build's own pack, PAL, with an NTSC twin; "Invincible" and "Smooth scrolling" components of their own (`contrawide`, `tools/build.py --pack`) |
//! | Super Mario Club (Japan) | English translation (Famicom Network System) | a hack pack of two components, "English translation" and "Fast connection" (both on by default): the PRG-ROM bytes the translation changes, the kanji ROM's button glyphs written as text; two bytes of the "Connecting" animation's script; no code; the cartridge packaged with the kanji ROM by its signatures (`smcen`, `tools/build.py --pack`) |

/// One built-in patch.
#[derive(Debug, Clone, Copy)]
#[allow(clippy::struct_excessive_bools)] // one flag per boot setting of the extension
pub struct BuiltinPatch {
    /// What the patch does, for the log.
    pub name: &'static str,
    /// The game, as the names of its ROMs and profiles start ("Zelda II").
    pub game: &'static str,
    /// The name of the ROM it is made for, as the No-Intro set has it.
    pub rom_name: &'static str,
    /// CRC-32 of the ROM data the patch applies to, iNES header excluded.
    pub source_crc: u32,
    /// The patch or hack pack bytes: the pack of the file [`Self::pack_file`] once
    /// [`patches`] has loaded it, or the bytes built into the core.
    pub bps: &'static [u8],
    /// The hack pack's file name in the packs folder (`zxpk/`, see [`crate::pack_files`]), or
    /// empty when the bytes are built into the core.
    pub pack_file: &'static str,
    /// The options the player can turn on or off (a menu of the host), told to the ROM through
    /// the widescreen extension's `$500A`.
    pub options: &'static [HackOption],
    /// Puts right, in CPU RAM, a machine restored from a state made the other way (with the
    /// patch while it is off, or without it while it is on): the video memory of one is not laid
    /// out as the other expects, so the game is sent back to a step that redraws it.
    pub after_other_way_state: Option<fn(&mut [u8])>,
    /// An advanced mode of the game's widescreen (Rust-only, owner request): applied only when
    /// the player asks for it, the game widening without it through its margin decoder alone.
    pub advanced: bool,
    /// The widescreen extension unlocked at power-on and reset with its PRG window open on
    /// (`$5008`, `$5009`): for a ROM with no room left for the code that would unlock it, whose
    /// reset can then jump straight into the window.
    pub boot_window: Option<(u8, u8)>,
    /// With `boot_window`, the window stops at `$5FFF` from power-on (`$5007` bit 4 clear): for
    /// a game with PRG-RAM at `$6000-$7FFF` (Metroid), which it reads before the hack's code
    /// has run. Otherwise the boot window covers `$6000-$7FFF` too, a ROM with no room for
    /// anything there.
    pub boot_window_keeps_prg_ram: bool,
    /// The widescreen extension unlocked at power-on, reset and restore with its execution zone
    /// on (`$500B` = `$80`): a hack pack whose code runs at `$2000`-`$3FFF`, shown to the CPU's
    /// instruction fetches only (`WideExtension::zone_offset`).
    pub boot_zone: bool,
    /// With `boot_zone`, the zone holds the extension's registers and RAM at `$3000`-`$3FFF` for
    /// the pack's own instructions (`$500B` bit 6), its code below `$3000`: a pack whose game
    /// uses `$5000`-`$5FFF` (MMC5, Namco 163), or any pack assembled for it.
    pub zone_data: bool,
    /// The game's wait for the next frame, first to last address of its loop: the overclock
    /// (`$5006`) ends as soon as the CPU is there, the cycles left being of no use to the game
    /// (Rust-only, owner request: "yield"; the same game, the CPU time only when a frame needs it).
    pub idle_loop: Option<(u16, u16)>,
}

/// Name of the Zelda II (USA) widescreen patch.
pub const ZELDA2_USA: &str = "Zelda II (USA) widescreen";
/// Name of the Zelda II (Europe) widescreen patch, and of its Rev 1's (the same pack).
pub const ZELDA2_EUROPE: &str = "Zelda II (Europe) widescreen";
pub const ZELDA2_EUROPE_REV1: &str = "Zelda II (Europe) (Rev 1) widescreen";
/// Name of the Zelda II (Europe) (Rev 2) widescreen patch.
pub const ZELDA2_EUROPE_REV2: &str = "Zelda II (Europe) (Rev 2) widescreen";
/// Name of the Zelda II (USA) MMC5 patch's widescreen patch (advanced mode).
pub const ZELDA2_USA_MMC5: &str = "Zelda II (USA) (MMC5) widescreen";

/// The options of the European builds of the Zelda II hack (those of the USA one).
const ZELDA2_OPTIONS: &[HackOption] = &[
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
];

/// Name of the Mega Man 2 (USA) widescreen patch.
pub const MEGAMAN2_USA: &str = "Mega Man 2 (USA) widescreen";
/// Name of the Mega Man 2 (Europe) widescreen patch (advanced mode).
pub const MEGAMAN2_EUROPE: &str = "Mega Man 2 (Europe) widescreen";
/// Name of the Rockman 2 (Japan) widescreen patch (advanced mode).
pub const ROCKMAN2_JAPAN: &str = "Rockman 2 (Japan) widescreen";

/// Name of the Super Mario Bros. (World) widescreen patch (advanced mode).
pub const SMB1_WORLD: &str = "Super Mario Bros. (World) widescreen";
/// Name of the Super Mario Bros. (Europe) widescreen patch (advanced mode).
pub const SMB1_EUROPE: &str = "Super Mario Bros. (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code (advanced mode).
pub const SMB1_EUROPE_NTSC: &str = "Super Mario Bros. (Europe) (NTSC) widescreen";

/// Name of the Ninja Gaiden III (USA) widescreen patch (advanced mode).
pub const NG3_USA: &str = "Ninja Gaiden III (USA) widescreen";
/// Name of the Ninja Ryuuken Den III (Japan) widescreen patch (advanced mode).
pub const NG3_JAPAN: &str = "Ninja Ryuuken Den III (Japan) widescreen";
/// Name of the Shadow of the Ninja (USA) widescreen patch (advanced mode).
pub const SHADOW_OF_THE_NINJA_USA: &str = "Shadow of the Ninja (USA) widescreen";
/// Name of the Yami no Shigotonin Kage (Japan) widescreen patch (advanced mode).
pub const YAMI_NO_SHIGOTONIN_KAGE_JAPAN: &str = "Yami no Shigotonin Kage (Japan) widescreen";
/// Name of the Blue Shadow (Europe) widescreen patch (advanced mode, PAL).
pub const BLUE_SHADOW_EUROPE: &str = "Blue Shadow (Europe) widescreen";
/// Shatterhand (USA): a hack pack (lot WIDE-NEW, `shatterhandwide`).
pub const SHATTERHAND_USA: &str = "Shatterhand (USA) widescreen";
/// Shatterhand (Europe), PAL: the USA hack built for its code.
pub const SHATTERHAND_EUROPE: &str = "Shatterhand (Europe) widescreen";
/// Tokkyuu Shirei Solbrain (Japan): the USA hack built for its code.
pub const SOLBRAIN_JAPAN: &str = "Tokkyuu Shirei Solbrain (Japan) widescreen";
/// Name of the Batman - The Video Game (USA) widescreen patch (advanced mode).
pub const BATMAN_USA: &str = "Batman - The Video Game (USA) widescreen";
/// Name of the Batman - The Video Game (Europe) widescreen patch (advanced mode).
pub const BATMAN_EUROPE: &str = "Batman - The Video Game (Europe) widescreen";
/// Name of the Batman (Japan) widescreen patch (advanced mode).
pub const BATMAN_JAPAN: &str = "Batman (Japan) widescreen";
/// Name of the Nova the Squirrel pack (testing aids only, no widescreen yet).
pub const NOVA_THE_SQUIRREL: &str = "Nova the Squirrel";
/// Name of the Kirby's Adventure (USA) (Rev 1) pack: the widescreen's "No slowdown" (the margins
/// are the margin decoder's).
pub const KIRBY_USA_REV1: &str = "Kirby's Adventure (USA) (Rev 1) widescreen";
/// Name of the Kirby's Adventure (USA) widescreen patch.
pub const KIRBY_USA: &str = "Kirby's Adventure (USA) widescreen";
/// Name of the Kirby's Adventure (Canada) widescreen patch.
pub const KIRBY_CANADA: &str = "Kirby's Adventure (Canada) widescreen";
/// Name of the Hoshi no Kirby - Yume no Izumi no Monogatari (Japan) widescreen patch.
pub const KIRBY_JAPAN: &str = "Hoshi no Kirby - Yume no Izumi no Monogatari (Japan) widescreen";
/// Name of the Kirby's Adventure (Europe) widescreen patch.
pub const KIRBY_EUROPE: &str = "Kirby's Adventure (Europe) widescreen";
/// Name of the Kirby's Adventure (Europe) widescreen patch.
pub const KIRBY_EUROPE_NTSC: &str = "Kirby's Adventure (Europe) (NTSC) widescreen";
/// Name of the Kirby's Adventure (Germany) widescreen patch.
pub const KIRBY_GERMANY: &str = "Kirby's Adventure (Germany) widescreen";
/// Name of the Faxanadu (USA) pack (testing aids only: its widescreen is the margin decoder's).
pub const FAXANADU_USA: &str = "Faxanadu (USA) aids";
/// Name of the Faxanadu (Europe) pack, and of its NTSC twin.
pub const FAXANADU_EUROPE: &str = "Faxanadu (Europe) aids";
pub const FAXANADU_EUROPE_NTSC: &str = "Faxanadu (Europe) (NTSC) aids";
/// Name of the Faxanadu (Japan) pack.
pub const FAXANADU_JAPAN: &str = "Faxanadu (Japan) aids";
/// Name of the `FlappyZaxNes` widescreen patch.
pub const FLAPPYZAXNES: &str = "FlappyZaxNes widescreen";
/// Name of the Super Mario Bros. 2 (USA) widescreen patch (advanced mode).
pub const SMB2_USA: &str = "Super Mario Bros. 2 (USA) widescreen";
/// Name of the Super Mario Bros. 2 (USA) (Rev 1) widescreen patch (advanced mode).
pub const SMB2_USA_REV1: &str = "Super Mario Bros. 2 (USA) (Rev 1) widescreen";
/// Name of the Super Mario Bros. 3 (USA) (Rev 1) widescreen patch (advanced mode).
pub const SMB3_USA: &str = "Super Mario Bros. 3 (USA) (Rev 1) widescreen";
/// Name of the Super Mario Bros. 3 (Japan) (Rev 1) widescreen patch (advanced mode).
pub const SMB3_JAPAN_REV1: &str = "Super Mario Bros. 3 (Japan) (Rev 1) widescreen";
/// Name of the Super Mario Bros. 3 (Japan) widescreen patch (advanced mode).
pub const SMB3_JAPAN: &str = "Super Mario Bros. 3 (Japan) widescreen";
/// Name of the Super Mario Bros. 3 (Europe) widescreen patch (advanced mode).
pub const SMB3_EUROPE: &str = "Super Mario Bros. 3 (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code (advanced mode).
pub const SMB3_EUROPE_NTSC: &str = "Super Mario Bros. 3 (Europe) (NTSC) widescreen";
/// Name of the Super Mario Bros. 3Mix (rev 2B) widescreen patch (advanced mode).
pub const SMB3MIX: &str = "Super Mario Bros. 3Mix (rev 2B) widescreen";
/// Name of the Castlevania (USA) widescreen patch (advanced mode).
pub const CASTLEVANIA_USA: &str = "Castlevania (USA) widescreen";
/// Name of the Castlevania (USA) (Rev 1) widescreen patch (advanced mode).
pub const CASTLEVANIA_USA_REV1: &str = "Castlevania (USA) (Rev 1) widescreen";
/// Name of the Castlevania (Europe) widescreen patch (advanced mode).
pub const CASTLEVANIA_EUROPE: &str = "Castlevania (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code (advanced mode).
pub const CASTLEVANIA_EUROPE_NTSC: &str = "Castlevania (Europe) (NTSC) widescreen";
/// Name of the Castlevania (PlayChoice-10) widescreen patch (advanced mode).
pub const CASTLEVANIA_PC10: &str = "Castlevania (PlayChoice-10) widescreen";
/// Name of the Akumajou Dracula (Japan) widescreen patch (advanced mode).
pub const AKUMAJOU_DRACULA_JAPAN: &str = "Akumajou Dracula (Japan) widescreen";
/// Name of the Adventure Island (USA) widescreen patch (advanced mode).
pub const ADVENTURE_ISLAND_USA: &str = "Adventure Island (USA) widescreen";
/// Name of the Adventure Island Classic (Europe) widescreen patch (advanced mode).
pub const ADVENTURE_ISLAND_EUROPE: &str = "Adventure Island Classic (Europe) widescreen";
/// Name of the Takahashi Meijin no Bouken-jima (Japan) widescreen patch (advanced mode).
pub const ADVENTURE_ISLAND_JAPAN: &str = "Takahashi Meijin no Bouken-jima (Japan) widescreen";
/// Name of the Kiddy Sun in Fantasia (Asia) widescreen patch (advanced mode).
pub const ADVENTURE_ISLAND_KIDDY_SUN: &str = "Kiddy Sun in Fantasia (Asia) widescreen";
/// Name of the Excitebike (Japan, USA) widescreen patch (advanced mode).
pub const EXCITEBIKE: &str = "Excitebike (Japan, USA) widescreen";
/// Name of the Excitebike (Europe) widescreen patch (advanced mode).
pub const EXCITEBIKE_EUROPE: &str = "Excitebike (Europe) widescreen";
/// Name of the Final Fantasy (USA) widescreen patch (advanced mode).
pub const FINAL_FANTASY_USA: &str = "Final Fantasy (USA) widescreen";
/// Name of the Final Fantasy (Japan) widescreen patch (advanced mode).
pub const FINAL_FANTASY_JAPAN: &str = "Final Fantasy (Japan) widescreen";
/// Name of the Metal Force (Korea) widescreen patch (advanced mode).
pub const METALFORCE_KOREA: &str = "Metal Force (Korea) widescreen";
/// Name of the Blaster Master (USA) widescreen patch (advanced mode).
pub const BLASTERMASTER_USA: &str = "Blaster Master (USA) widescreen";
/// Name of the DuckTales 2 (USA) widescreen patch (advanced mode).
pub const DUCKTALES2_USA: &str = "DuckTales 2 (USA) widescreen";
/// Names of the DuckTales 2 (Europe), (France), (Germany) and (Japan) widescreen patches.
pub const DUCKTALES2_EUROPE: &str = "DuckTales 2 (Europe) widescreen";
pub const DUCKTALES2_FRANCE: &str = "DuckTales 2 (France) widescreen";
pub const DUCKTALES2_GERMANY: &str = "DuckTales 2 (Germany) widescreen";
pub const DUCKTALES2_JAPAN: &str = "DuckTales 2 (Japan) widescreen";
/// Name of the Chou-Wakusei Senki `MetaFight` (Japan) widescreen patch (advanced mode).
pub const BLASTERMASTER_JAPAN: &str = "Chou-Wakusei Senki MetaFight (Japan) widescreen";
/// Name of the Blaster Master (Europe) widescreen patch (advanced mode).
pub const BLASTERMASTER_EUROPE: &str = "Blaster Master (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code (advanced mode).
pub const BLASTERMASTER_EUROPE_NTSC: &str = "Blaster Master (Europe) (NTSC) widescreen";
/// Name of the Journey to Silius (USA) widescreen patch (advanced mode).
pub const JOURNEYTOSILIUS_USA: &str = "Journey to Silius (USA) widescreen";
/// Name of the Journey to Silius (Europe) widescreen patch (advanced mode).
pub const JOURNEYTOSILIUS_EUROPE: &str = "Journey to Silius (Europe) widescreen";
/// Name of the Raf World (Japan) widescreen patch (advanced mode).
pub const RAFWORLD_JAPAN: &str = "Raf World (Japan) widescreen";
/// Name of the Metroid (USA) widescreen patch (advanced mode).
pub const METROID_USA: &str = "Metroid (USA) widescreen";
/// Name of the Metroid (Europe) widescreen patch (advanced mode).
pub const METROID_EUROPE: &str = "Metroid (Europe) widescreen";
/// Name of the Chip 'n Dale Rescue Rangers (USA) widescreen patch (advanced mode).
pub const CHIPNDALE_USA: &str = "Chip 'n Dale Rescue Rangers (USA) widescreen";
/// Name of the Chip 'n Dale Rescue Rangers (Europe) widescreen patch (advanced mode).
pub const CHIPNDALE_EUROPE: &str = "Chip 'n Dale Rescue Rangers (Europe) widescreen";
/// Name of the `DuckTales` (USA) widescreen patch (advanced mode).
pub const DUCKTALES_USA: &str = "DuckTales (USA) widescreen";
/// Name of the `DuckTales` (Europe) widescreen patch (advanced mode).
pub const DUCKTALES_EUROPE: &str = "DuckTales (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code (advanced mode).
pub const DUCKTALES_EUROPE_NTSC: &str = "DuckTales (Europe) (NTSC) widescreen";
/// Name of the Wanpaku Duck Yume Bouken (Japan) widescreen patch (advanced mode).
pub const DUCKTALES_JAPAN: &str = "Wanpaku Duck Yume Bouken (Japan) widescreen";
/// Name of the Contra (USA) widescreen patch.
pub const CONTRA_USA: &str = "Contra (USA) widescreen";
/// Name of the Probotector (Europe) widescreen patch.
pub const PROBOTECTOR_EUROPE: &str = "Probotector (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code.
pub const PROBOTECTOR_EUROPE_NTSC: &str = "Probotector (Europe) (NTSC) widescreen";
/// Name of the Mega Man (USA) widescreen patch (advanced mode).
pub const MEGAMAN1_USA: &str = "Mega Man (USA) widescreen";
/// Name of the Mega Man (Europe) widescreen patch (advanced mode).
pub const MEGAMAN1_EUROPE: &str = "Mega Man (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code (advanced mode).
pub const MEGAMAN1_EUROPE_NTSC: &str = "Mega Man (Europe) (NTSC) widescreen";
/// Name of the Ghosts'n Goblins (USA) widescreen patch (advanced mode).
pub const GHOSTSNGOBLINS_USA: &str = "Ghosts'n Goblins (USA) widescreen";
/// Name of the Ghost'n Goblins (Europe) widescreen patch (advanced mode).
pub const GHOSTSNGOBLINS_EUROPE: &str = "Ghost'n Goblins (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code (advanced mode).
pub const GHOSTSNGOBLINS_EUROPE_NTSC: &str = "Ghost'n Goblins (Europe) (NTSC) widescreen";
/// Name of the Makaimura (Japan) widescreen patch (advanced mode).
pub const MAKAIMURA_JAPAN: &str = "Makaimura (Japan) widescreen";
/// Name of the Mega Man 3 (USA) widescreen patch (advanced mode).
pub const MEGAMAN3_USA: &str = "Mega Man 3 (USA) widescreen";
/// Name of the Rockman 3 (Japan) widescreen patch (advanced mode).
pub const ROCKMAN3_JAPAN: &str = "Rockman 3 (Japan) widescreen";
/// Name of the Mega Man 3 (Europe) widescreen patch (advanced mode).
pub const MEGAMAN3_EUROPE: &str = "Mega Man 3 (Europe) widescreen";
/// Name of the same patch for an NTSC ROM of the European code (advanced mode).
pub const MEGAMAN3_EUROPE_NTSC: &str = "Mega Man 3 (Europe) (NTSC) widescreen";
/// Name of the Mega Man 3 (Europe) (Rev 1) widescreen patch (advanced mode).
pub const MEGAMAN3_EUROPE_REV1: &str = "Mega Man 3 (Europe) (Rev 1) widescreen";
/// Name of the same patch for an NTSC ROM of the Rev 1's code (advanced mode).
pub const MEGAMAN3_EUROPE_REV1_NTSC: &str = "Mega Man 3 (Europe) (Rev 1) (NTSC) widescreen";
/// Name of the Mega Man 4 (USA) widescreen patch (advanced mode).
pub const MEGAMAN4_USA: &str = "Mega Man 4 (USA) widescreen";
/// Name of the Mega Man 4 (USA) (Rev 1) widescreen patch (advanced mode).
pub const MEGAMAN4_USA_REV1: &str = "Mega Man 4 (USA) (Rev 1) widescreen";
/// Name of the Mega Man 4 (Europe) widescreen patch (advanced mode).
pub const MEGAMAN4_EUROPE: &str = "Mega Man 4 (Europe) widescreen";
/// Name of the Mega Man 5 (USA) widescreen patch (advanced mode).
pub const MEGAMAN5_USA: &str = "Mega Man 5 (USA) widescreen";
/// Name of the Mega Man 5 (Europe) widescreen patch (advanced mode).
pub const MEGAMAN5_EUROPE: &str = "Mega Man 5 (Europe) widescreen";
/// Name of the Mega Man 6 (USA) widescreen patch (advanced mode).
pub const MEGAMAN6_USA: &str = "Mega Man 6 (USA) widescreen";
/// Name of the Rockman 6 (Japan) widescreen patch (advanced mode).
pub const ROCKMAN6_JAPAN: &str = "Rockman 6 (Japan) widescreen";
/// Name of the Felix the Cat (USA) widescreen patch (advanced mode).
pub const FELIX_USA: &str = "Felix the Cat (USA) widescreen";
/// Name of the Felix the Cat (Europe) widescreen patch (advanced mode).
pub const FELIX_EUROPE: &str = "Felix the Cat (Europe) widescreen";

/// The options of the Felix the Cat pack: the objects in the margins, the overclock, a testing
/// aid and the smooth scrolling, components of their own.
const FELIX_OPTIONS: &[HackOption] = &[
    // The objects of the game's window (it runs them some 96 pixels past each edge of the
    // screen) drawn in the margins; off, the sprites stay on the original screen.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No damage from a touch (pits and the timer still take a life).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // A testing aid: Select in a stage ends it ($03B7, the game's "stage over", held until the
    // stage changes); the game's own end of the stage follows, then the next one.
    HackOption {
        key: "level_select",
        label: "Level select (Select: next stage)",
        label_fr: "Sélecteur de niveau (Select : niveau suivant)",
        bit: 4,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($B7:$B9, Felix's x fraction $062C when it follows him) reported at the
    // gameplay loop's wait (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The stage map's objects of the columns past the game's window, within the wide view, made
    // ahead (the game's own spawn) asleep: drawn, not run, touching nothing, woken where the
    // game would make them; off, they appear where the game makes them (its window, some 96
    // pixels past the screen: past it the game keeps no terrain they could live on).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The enemies asleep in the margins drawn in grey (`$3101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // The reserve: the objects made ahead kept in 16 extra objects, the game's slots left to its
    // own spawns (read at `$501D`).
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// Name of the Jackie Chan's Action Kung Fu (USA) widescreen patch.
pub const JACKIECHAN_USA: &str = "Jackie Chan's Action Kung Fu (USA) widescreen";
/// Name of the Jackie Chan's Action Kung Fu (Europe) widescreen patch (advanced mode).
pub const JACKIECHAN_EUROPE: &str = "Jackie Chan's Action Kung Fu (Europe) widescreen";
/// Name of the Jackie Chan (Japan) widescreen patch (advanced mode).
pub const JACKIECHAN_JAPAN: &str = "Jackie Chan (Japan) widescreen";

/// Name of the Kung Fu (Japan, USA) widescreen patch.
pub const KUNGFU: &str = "Kung Fu (Japan, USA) widescreen";

const KUNGFU_OPTIONS: &[HackOption] = &[
    // The objects 40 pixels past the wide view kept and drawn in the margins; off, the original
    // screen's window (40 pixels past its edges).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No damage to the player (the timer still takes a life).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The playfield's scroll ($65:$12) reported at the NMI's end.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A testing aid: Select out of the pause ends the floor as the game's end of a floor does
    // (the next floor, the fifth followed by the first).
    HackOption {
        key: "level_select",
        label: "Level select (Select: next floor)",
        label_fr: "Sélecteur de niveau (Select : étage suivant)",
        bit: 4,
        default: false,
    },
    // The enemies the game sends in at the screen's edges (10 pixels past them) sent in at the
    // wide view's; needs margin_enemies.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // The reserve: walkers sent in at the wide view's edge wait outside the game's four slots
    // (8 entries) until they reach the place the game sends them in at; needs
    // margin_edge_spawns.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// Name of the City Connection (USA) widescreen patch.
pub const CITYCONNECTION_USA: &str = "City Connection (USA) widescreen";

const CITYCONNECTION_USA_OPTIONS: &[HackOption] = &[
    // The objects past the screen's edges kept (a high byte to each one's x) and drawn in the
    // margins until M + 16 pixels out, or until the game sends a new one into the slot (then
    // they go on as pictures); off, removed at the edge as in the game.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No death from a cat or a police car.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The scroll ($25:$24) reported at the NMI's end.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A testing aid: Select ends the stage as painting its last road does; the next stage
    // follows.
    HackOption {
        key: "level_select",
        label: "Level select (Select: next stage)",
        label_fr: "Sélecteur de niveau (Select : niveau suivant)",
        bit: 4,
        default: false,
    },
    // On, the car's oil cans are removed at the screen's edges as in the game; off, they fly on
    // into the margins and hit the enemies there (the heavy enemies' touch test on the whole x).
    HackOption {
        key: "clarice_attacks_4_3",
        label: "Oil cans limited to 4:3",
        label_fr: "Bidons d'huile limités au 4:3",
        bit: 7,
        default: false,
    },
];

/// Name of the Gradius (USA) widescreen patch.
pub const GRADIUS_USA: &str = "Gradius (USA) widescreen";
/// Name of the Gradius (Europe) widescreen patch (PAL), of its NTSC twin and of Gradius (Japan)'s.
pub const GRADIUS_EUROPE: &str = "Gradius (Europe) widescreen";
pub const GRADIUS_EUROPE_NTSC: &str = "Gradius (Europe) (NTSC) widescreen";
pub const GRADIUS_JAPAN: &str = "Gradius (Japan) widescreen";

const GRADIUS_USA_OPTIONS: &[HackOption] = &[
    // The enemies live in the margins, records of the hack out of the game's 10 slots: the stage's
    // list read M pixels ahead (each enemy shown where the game will make it), the enemies leaving
    // the left edge going on there until M + 16 pixels out; off, only the screen's enemies.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No death from a touch (an object, a shot, the terrain): it goes on as when the shield
    // takes it, the shield kept.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($3F:$3E) and its fraction ($3D) reported at the NMI's end.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A testing aid: Select while flying sets $1B bit 4 ($96A5), as the stage's end after its
    // boss does: the game goes on to the next stage.
    HackOption {
        key: "level_select",
        label: "Level select (Select: next stage)",
        label_fr: "Sélecteur de niveau (Select : niveau suivant)",
        bit: 4,
        default: false,
    },
    // The enemies read ahead asleep: scrolled with the stage, not run, dropped when the game makes
    // them at the screen's edge; off, they run their own handlers in the margin and take a game
    // slot when they reach the screen.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The enemies asleep in the margins drawn in grey ($3401 + 4n bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // The ship's shots past the screen's right edge go on into the margin and hit its enemies
    // with the game's own hit ($A1FA, $A226, $A1CD, $BFE2); on, removed at the 4:3 edge.
    HackOption {
        key: "vicviper_attacks_4_3",
        label: "Vic Viper's shots limited to 4:3",
        label_fr: "Tirs du Vic Viper limit\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
    // The generators' fighters ($C686: stage 3's $1B = $82 phase and the boss phases) sent from
    // the wide view's right edge, three at a time at most (read at $501D); off, from the screen's
    // edge. Stage 5's generator ($C653) keeps the game's x 240 (gradiuswide's doc).
    HackOption {
        key: "margin_edge_spawns",
        label: "Generators' fighters from the wide edge",
        label_fr: "Chasseurs des g\u{e9}n\u{e9}rateurs depuis le bord large",
        bit: 8,
        default: true,
    },
    // The margins' enemies are the hack's 16 records, a game slot kept free when one reaches
    // the screen; off, they count against the game's free slots (read at $501D).
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // With margin_reserve off, the asleep records are not counted against the free slots.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until the screen's edge)",
        label_fr: "Ennemis fig\u{e9}s sans case (images jusqu'au bord de l'\u{e9}cran)",
        bit: 10,
        default: false,
    },
];

/// Name of the Power Blade (USA) widescreen patch.
pub const POWERBLADE_USA: &str = "Power Blade (USA) widescreen";
/// Name of the Power Blade (Europe) widescreen patch.
pub const POWERBLADE_EUROPE: &str = "Power Blade (Europe) widescreen";

const POWERBLADE_USA_OPTIONS: &[HackOption] = &[
    // The sector's list makes its enemies at the wide view's edges and they live, move and are
    // drawn in the whole margin (their page kept by the pack, -2 to 2; past the game's collision
    // map the sector's terrain from ROM through the decoder's terrain port), their distances to
    // Nova on 16 bits, their shots and children on their own page with
    // margin_freeze off; the game code run for them owed back to the game's time (no lag of their
    // own): the pack's `margin_enemies` component.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An entry the margins make ahead runs its first step (its picture), then waits until it is on
    // the screen's page, where the game makes it.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins (made ahead, woken at the screen's edge)",
        label_fr: "Ennemis endormis dans les marges (faits en avance, r\u{e9}veill\u{e9}s au bord de l'\u{e9}cran)",
        bit: 5,
        default: false,
    },
    // The asleep enemies (and their pictures) drawn in grey.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: Nova's blades removed at the screen's edge, as the original. Off: they fly into the
    // margins (to 64 pixels past the objects' margin), find the walls and hit the enemies there.
    HackOption {
        key: "nova_attacks_4_3",
        label: "Nova's blades limited to 4:3",
        label_fr: "Lames de Nova limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // A margin's spawn leaves two of the list's six slots free and waits when it cannot; when the
    // game's own edge finds them full, it takes back a slot the margins hold.
    HackOption {
        key: "margin_reserve",
        label: "Room kept for the screen's enemies (the margins leave two slots free)",
        label_fr: "Place gard\u{e9}e pour les ennemis de l'\u{e9}cran (les marges laissent deux emplacements libres)",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: a picture drawn by the game's metasprites until the
    // game's own edge makes it.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until the screen's edge)",
        label_fr: "Ennemis endormis sans case (images jusqu'au bord de l'\u{e9}cran)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($69:$6A) reported at the NMI's last call, in play.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy's touch or shot costs no life, the time's end no longer kills and the power suit is
    // not worn down; the pits and the deadly tiles still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (no time out; pits and spikes still kill)",
        label_fr: "Invincible (pas de fin du temps ; les trous et les pics tuent toujours)",
        bit: 1,
        default: false,
    },
    // Select on the sector map moves the cursor to the next of the seven places, the gate too;
    // Start begins that sector the game's way.
    HackOption {
        key: "level_select",
        label: "Level select (Select on the sector map: next sector, the gate too)",
        label_fr: "Choix du niveau (Select sur la carte des secteurs : secteur suivant, la porte aussi)",
        bit: 4,
        default: false,
    },
];

/// Name of the Legend of Kage, The (USA) widescreen patch.
pub const LEGEND_OF_KAGE_USA: &str = "The Legend of Kage (USA) widescreen";

const LEGEND_OF_KAGE_USA_OPTIONS: &[HackOption] = &[
    // The ninjas past the screen's edges kept (each one's x given a high byte) until M + 16
    // pixels out and drawn in the margins; off, removed past the screen's edge as in the game.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The ninjas the game sends in at the screen's edges (x 3 and 245) sent in at the wide
    // view's; needs margin_enemies.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // The player's hit ($9B58: the enemies, their blades and shots) ends at once.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The scroll ($0106 bit 0 : $0109) reported at the end of the NMI's commit.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A testing aid: Select in play ends the stretch as the game's own end of it does
    // ($D1 = $FF); the next one follows.
    HackOption {
        key: "level_select",
        label: "Level select (Select: next stage)",
        label_fr: "Sélecteur de niveau (Select : niveau suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Goonies (Japan) widescreen patch.
pub const GOONIES_JAPAN: &str = "The Goonies (Japan) widescreen";

const GOONIES_JAPAN_OPTIONS: &[HackOption] = &[
    // The objects past the screen's edges (the game keeps them up to 64 pixels out) drawn in
    // the margins the room shows and kept until M + 32 pixels out; off, the original screen.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The life's losses ($BE36, $9F bit 7) skipped, its gains kept.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The scroll ($80 bit 0 : $18) reported before the NMI's game logic.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The NMI's read of the pads ($8101): in play, Select puts the camera on the next stage's
    // first screen (the game's table $D7CC) and enters it as a door does ($CA43).
    HackOption {
        key: "level_select",
        label: "Level select (Select: next stage)",
        label_fr: "Sélecteur de niveau (Select : niveau suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Castlevania II - Simon's Quest (USA) widescreen patch.
pub const CASTLEVANIA2_USA: &str = "Castlevania II: Simon's Quest (USA) widescreen";

const CASTLEVANIA2_USA_OPTIONS: &[HackOption] = &[
    // The objects across the screen's edge kept within M + 32 pixels, drawn in the margins, the
    // area's list making them at the wide view's edges; off, the game's 64 pixels.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No life lost ($D356 returns at once): the enemies, their shots, the marshes.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The scroll ($FF bit 0 : $FD) reported at the NMI's frame step.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The objects the area's list makes ahead, at the wide view's edges, asleep: their routine
    // not run (bank 1 $81AA) until they reach the screen's page, where the game makes them, or
    // are hit; still moved with the scroll. Off, they act at once.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins (made ahead, woken at the screen's edge)",
        label_fr: "Ennemis figés dans les marges (créés en avance, réveillés au bord de l'écran)",
        bit: 5,
        default: false,
    },
    // The asleep enemies (and their pictures) drawn in grey.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // On, the whip and the sub-weapons hit only what the game lets them hit (on the screen,
    // not at its 8-pixel edges); off, also the enemies hidden at the edges and in the margins,
    // their distance tested on 16 bits (bank 1 $88E3, $8986, $89D4).
    HackOption {
        key: "simon_attacks_4_3",
        label: "Simon's attacks limited to 4:3",
        label_fr: "Attaques de Simon limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The generators (kind $0D: one more every 64 frames) send in the wide view, what they send
    // on their page; off, only on the screen, as the game.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators also send in the margins",
        label_fr: "Les générateurs d'ennemis envoient aussi dans les marges",
        bit: 8,
        default: true,
    },
    // The play's test of Select for the menu ($D332): with Left or Right held, the previous or
    // next of the seven towns ($50 0-6), through the game's change of area ($2C = $0A).
    HackOption {
        key: "level_select",
        label: "Level select (hold Left / Right, press Select: previous / next town)",
        label_fr: "Sélecteur de niveau (gauche / droite maintenu, Select : ville précédente / suivante)",
        bit: 4,
        default: false,
    },
    // An object made at a wide edge only with two enemy slots (6-17) free, and kept past the
    // game's 64 pixels only while one is: the margins never take the last slot.
    HackOption {
        key: "margin_reserve",
        label: "The margins' enemies never take the last free slot",
        label_fr: "Les ennemis des marges ne prennent jamais la dernière case libre",
        bit: 9,
        default: true,
    },
    // With margin_freeze, the asleep enemies are pictures, not objects: the area's list makes
    // nothing ahead (the game makes each at the screen's edge, in its own slot), and each entry
    // waiting in a margin is drawn there, still, as the last picture of its kind in this area.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until the screen's edge)",
        label_fr: "Ennemis figés sans case (images jusqu'au bord de l'écran)",
        bit: 10,
        default: false,
    },
];

/// Name of the Legacy of the Wizard (USA) widescreen patch.
pub const LEGACY_OF_THE_WIZARD_USA: &str = "Legacy of the Wizard (USA) widescreen";

const LEGACY_OF_THE_WIZARD_USA_OPTIONS: &[HackOption] = &[
    // The objects (made with the room, living in all of it) drawn in the margins: their x on 16
    // bits at the game's draw ($C30D); off, the original screen's 16 columns.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No life lost ($E7CE, $E7DB return at once).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The scroll ($1D : $1C) of the frame's camera reported at the main loop's last call ($C0C3).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The play state's test of Select for the item selector ($D475): with Left or Right held,
    // the previous or next of twelve places (the home, the dungeon's entrance, ten rooms), through
    // the game's room entry ($D895, a door's).
    HackOption {
        key: "level_select",
        label: "Level select (hold Left / Right, press Select: previous / next place)",
        label_fr: "Sélecteur de niveau (gauche / droite maintenu, Select : lieu précédent / suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Castlevania III - Dracula's Curse (USA) widescreen patch.
pub const CASTLEVANIA3_USA: &str = "Castlevania III: Dracula's Curse (USA) widescreen";

const CASTLEVANIA3_USA_OPTIONS: &[HackOption] = &[
    // The objects past the screen's edges (the game keeps them on the other page up to 48
    // pixels out) drawn in the margins and kept until M + 48 pixels out (120 at most); off, the
    // original screen.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The spawners that send their enemies in at the screen's edges (x 8 and 248, bank $14)
    // send them from E pixels farther (E = the margin, 104 at most), on the other page; the
    // kinds the game removes at once there stay at its edges. Needs margin_enemies.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // The damage a hit deals ($8263 of bank $1C) is none; pits and crushers stay deadly.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($57:$56, fraction $58) reported at the NMI's copy of it ($E098).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A testing aid: Select on the title (there the same as Start) opens the game's own debug menu
    // (the room group, section, room and character; A and B change, Select moves, Start plays).
    HackOption {
        key: "level_select",
        label: "Level select (title: Select, room menu)",
        label_fr: "Sélecteur de niveau (titre : Select, menu des salles)",
        bit: 4,
        default: false,
    },
    // The spawners in the margins (on the other page, where their scripts make nothing) and the
    // room's columns past the loaded ones shown as still pictures of the enemy each will make,
    // taking no slot; the real one is made by the game's script once on the screen.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins (spawners shown ahead)",
        label_fr: "Ennemis figés dans les marges (générateurs montrés en avance)",
        bit: 5,
        default: false,
    },
    // Those pictures in grey.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // An object kept past the game's 48 pixels only while an enemy slot (1-12) is free.
    HackOption {
        key: "margin_reserve",
        label: "The margins' enemies never take the last free slot",
        label_fr: "Les ennemis des marges ne prennent jamais la dernière case libre",
        bit: 9,
        default: true,
    },
];

/// Name of the Legend of Zelda, The (USA) widescreen patch.
pub const ZELDA1_USA: &str = "The Legend of Zelda (USA) widescreen";

const ZELDA1_USA_OPTIONS: &[HackOption] = &[
    // A hit deals no damage: Link_BeHarmed's PRG-RAM copy ($7B5B) patched while the NMI's update
    // runs ($E570), its bytes the game's again before it ends; the push back stays.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
];

/// Name of the Legend of Zelda, The (USA) (Rev 1) widescreen patch.
pub const ZELDA1_USA_REV1: &str = "The Legend of Zelda (USA) (Rev 1) widescreen";

/// Name of the Legend of Zelda, The (USA) (Collector's Edition) widescreen patch.
pub const ZELDA1_USA_COLLECTORS: &str = "The Legend of Zelda (USA) (Collector's Edition) widescreen";

/// Name of the Legend of Zelda, The (USA) (Rev 1) (GameCube Edition) widescreen patch.
pub const ZELDA1_USA_GAMECUBE: &str = "The Legend of Zelda (USA) (GameCube Edition) widescreen";

/// Name of the Legend of Zelda, The (Europe) widescreen patch.
pub const ZELDA1_EUROPE: &str = "The Legend of Zelda (Europe) widescreen";

/// Name of the Legend of Zelda, The (Europe) (Rev 1) widescreen patch.
pub const ZELDA1_EUROPE_REV1: &str = "The Legend of Zelda (Europe) (Rev 1) widescreen";

/// Name of the Zelda no Densetsu 1 - The Hyrule Fantasy (Japan) widescreen patch.
pub const ZELDA1_JAPAN: &str = "Zelda no Densetsu 1 (Japan) widescreen";

/// Name of the Castlevania III - Dracula's Curse (World) widescreen patch.
pub const CASTLEVANIA3_WORLD: &str = "Castlevania III: Dracula's Curse (World) widescreen";

/// Name of the Castlevania III - Dracula's Curse (USA) (Virtual Console) widescreen patch.
pub const CASTLEVANIA3_USA_VC: &str = "Castlevania III: Dracula's Curse (USA) (Virtual Console) widescreen";

/// Name of the Castlevania III - Dracula's Curse (Europe) widescreen patch.
pub const CASTLEVANIA3_EUROPE: &str = "Castlevania III: Dracula's Curse (Europe) widescreen";

/// Name of the Castlevania III - Dracula's Curse (Europe) (Virtual Console) widescreen patch.
pub const CASTLEVANIA3_EUROPE_VC: &str = "Castlevania III: Dracula's Curse (Europe) (Virtual Console) widescreen";

/// Name of the Akumajou Densetsu (Japan) widescreen patch.
pub const AKUMAJOU_DENSETSU_JAPAN: &str = "Akumajou Densetsu (Japan) widescreen";

/// Name of the Dragon Warrior (USA) widescreen patch.
pub const DRAGON_WARRIOR_USA: &str = "Dragon Warrior (USA) widescreen";

const DRAGON_WARRIOR_USA_OPTIONS: &[HackOption] = &[
    // The people of the towns and castles (the maps' only moving things: the fights are random)
    // drawn in the margins, where they walk in the original too (DoSprites, bank 0). Off: the
    // original screen.
    HackOption {
        key: "margin_enemies",
        label: "People in the margins",
        label_fr: "Habitants dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy's hit (PlayerHit, $ED29), the swamp ($CDDF) and the barriers ($CE44) take
    // no hit points.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The player's x in pixels ($91:) reported each frame (DoMMC1, $FDF4).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Select in the field: to the overworld by the next place (Tantagel, Brecconary, Garinham,
    // Kol, Rimuldar, Hauksness, Cantlin, Charlock), the Wyvern wing's way ($CAA2, $DB14).
    HackOption {
        key: "level_select",
        label: "Level select (in the field, Select: by the next town on the overworld)",
        label_fr: "S\u{e9}lecteur de niveau (sur le terrain, Select : pr\u{e8}s de la ville suivante, carte du monde)",
        bit: 4,
        default: false,
    },
];

/// Name of the Dragon Warrior (USA) (Rev 1) widescreen patch.
pub const DRAGON_WARRIOR_USA_REV1: &str = "Dragon Warrior (USA) (Rev 1) widescreen";

/// Name of the Crystalis (USA) widescreen patch.
pub const CRYSTALIS_USA: &str = "Crystalis (USA) widescreen";

const CRYSTALIS_USA_OPTIONS: &[HackOption] = &[
    // The area's objects (all made at its start, kept off the screen) drawn in the margins with
    // 16-bit sprite x; they stay out of the collisions there, as off the original screen; a
    // killed one comes back only out of the wide view ($E113). Off: the original screen.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A monster's hit skips the damage (bank $1A $9403, the game's own level-$11 skip);
    // the swamp and the poison take nothing ($EF95). The knockback stays.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The NMI's copy of the camera ($07D9:) reported ($F40A).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // In play, Left or Right held and Select pressed: the previous or next town (Leaf, Brynmaer, Oak,
    // Nadare's, Portoa, Amazones, Joel, Zombie Town, Swan, Shyron, Goa, Sahara), entered by the
    // game's own area change ($CAB6).
    HackOption {
        key: "level_select",
        label: "Level select (in play: hold Left / Right, press Select: previous / next town)",
        label_fr: "S\u{e9}lecteur de niveau (en jeu : gauche / droite maintenu, Select : ville pr\u{e9}c\u{e9}dente / suivante)",
        bit: 4,
        default: false,
    },
];

/// Name of the Double Dragon II: The Revenge (USA) widescreen patch.
pub const DD2_USA: &str = "Double Dragon II: The Revenge (USA) widescreen";

const DD2_USA_OPTIONS: &[HackOption] = &[
    // The objects past the screen (the game keeps them, enemies walk out and back) drawn in the
    // margins with 16-bit sprite x ($EAAF, the page reversal $D0E2 taking the high bytes
    // along); the thrown things removed past the margin across instead of 96 pixels out, up and
    // down the game's 96. Off: the original screen.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A hit and a decrease deal a player no damage (bank 5 $AEAC, $AEC8); pits, water and
    // falls stay deadly.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera across ($D1:) and down ($D3:$D2 negated), with the status bar's first line $B8,
    // reported where the frame's scroll is copied for the NMI ($D9C3).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Select on the title moves the starting mission on (the game's ten checkpoints); a new game
    // starts there ($F006, $EE31).
    HackOption {
        key: "level_select",
        label: "Level select (Select on the title: next starting mission)",
        label_fr: "S\u{e9}lecteur de niveau (Select sur le titre : mission de d\u{e9}part suivante)",
        bit: 4,
        default: false,
    },
    // On: a player's thrown knife, grenade, boomerang or baton in flight ($044A,X < 2) removed
    // 16 pixels past the 4:3 screen (bank 5 $A319). Off: they fly on into the margins and hit
    // there. The players themselves never leave the screen ($82F5): fists and kicks need nothing.
    HackOption {
        key: "billy_attacks_4_3",
        label: "Billy's and Jimmy's thrown weapons limited to 4:3",
        label_fr: "Armes lanc\u{e9}es de Billy et Jimmy limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // The enemies the game sends in at the screen's edge (bank 9 $BF76, $BF86) placed past the
    // margin, within the game's own range under the camera limits ($04A8-$04AB); needs
    // margin_enemies. No sleep in the margins nor extra slots: two enemy slots, made when one
    // frees, and the camera locked for each wave (dd2wide's doc).
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemies walk in from the widescreen edge",
        label_fr: "Ennemis entrant par le bord de l'\u{e9}cran \u{e9}largi",
        bit: 8,
        default: true,
    },
];

/// Name of the Double Dragon II: The Revenge (USA) (Rev 1) widescreen patch.
pub const DD2_USA_REV1: &str = "Double Dragon II: The Revenge (USA) (Rev 1) widescreen";

/// Name of the Double Dragon II: The Revenge (Europe) widescreen patch.
pub const DD2_EUROPE: &str = "Double Dragon II: The Revenge (Europe) widescreen";

/// Name of the Sou Setsu Ryuu II: The Revenge (Japan) widescreen patch.
pub const DD2_JAPAN: &str = "Sou Setsu Ryuu II: The Revenge (Japan) widescreen";

/// Name of the Crystalis (USA, Europe) (SNK 40th Anniversary Collection) widescreen patch.
pub const CRYSTALIS_USA_EUROPE: &str = "Crystalis (USA, Europe) (SNK 40th Anniversary Collection) widescreen";

/// Name of the Metal Storm (USA) widescreen patch.
pub const METALSTORM_USA: &str = "Metal Storm (USA) widescreen";

/// Name of the Juuryoku Soukou Metal Storm (Japan) widescreen patch.
pub const METALSTORM_JAPAN: &str = "Juuryoku Soukou Metal Storm (Japan) widescreen";

const METALSTORM_USA_OPTIONS: &[HackOption] = &[
    // The stage's enemies made, moving and drawn in the margins (up to 160 pixels), their bit read
    // by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A margin spawn sleeps (the object loop $DCE7 skips its script, collisions and fall)
    // until its list column reaches the game's own, or a shot reaches it.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies' sprites given the grey palette (the placers $F400 / $F489).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // The zones' generators (bank 5 $AF30, $B07C, $AF18) and bank 7's edge entries ($AB00)
    // placed at the wide view's edge.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // The player's shots keep the game's band ($DA8F): removed at the 4:3 edge.
    HackOption {
        key: "gunner_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // A margin spawn leaves 4 of the 20 enemy slots free for the game's own, else waits.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy is a record drawn by the game's draw ($F282, from $EBA6), its slot
    // given back.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Extra scanlines each frame ($FD04, the pads read at $FD3D): the game's logic ends in
    // one frame.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($0711:$0710, $0713) and its fraction reported each frame ($FD35).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The player's damage tests ($E5AF, bank 1 $BA1F and $B6EB) and the stage clock ($F5B4)
    // skipped; the crush ($907B, no invincibility test in the game) still kills.
    HackOption {
        key: "invincible",
        label: "Invincible (being crushed still kills)",
        label_fr: "Invincible (l'\u{e9}crasement tue toujours)",
        bit: 1,
        default: false,
    },
    // Select in play (bank 1 $ADC5): the stage's end, its tally, then the next stage.
    HackOption {
        key: "level_select",
        label: "Level select (Select in play clears the stage)",
        label_fr: "Choix du niveau (Select en jeu finit le stage)",
        bit: 4,
        default: false,
    },
];

/// The catalogue: every patch the core knows, the packs outside the repository by their file
/// name only. [`patches`] gives the ones whose bytes are there.
const CATALOGUE: [BuiltinPatch; 291] = [
    BuiltinPatch {
        name: ZELDA2_USA,
        game: "Zelda II",
        rom_name: "Zelda II - The Adventure of Link (USA)",
        source_crc: 0xBA32_2865,
        // A hack pack (see `crate::hack_pack`, built by `z2pack`): the code in the extension's
        // memory, the hooks checked and applied by the core; the ROM keeps its size.
        bps: include_bytes!("../patches/zelda2-usa-widescreen.zxpk"),
        pack_file: "",
        options: &[
            // The common margin options (WIDE-PARITY): off, the side view's enemies show and
            // spawn where the original screen has them (the background still widens).
            HackOption {
                key: "margin_enemies",
                label: "Enemies in the margins",
                label_fr: "Ennemis dans les marges",
                bit: 0,
                default: true,
            },
            // A testing aid, a component of its own (with or without the widescreen): no hit
            // hurts Link (pits and lava still kill).
            HackOption {
                key: "invincible",
                label: "Invincible",
                label_fr: "Invincible",
                bit: 1,
                default: false,
            },
            // Nearly a frame more of CPU time in the side view ($5006 = 255, ended once the game
            // waits for the next frame); off, the hack's 48 lines.
            HackOption {
                key: "no_slowdown",
                label: "No slowdown",
                label_fr: "Sans ralentissements",
                bit: 2,
                default: true,
            },
            // The side view's scroll ($072A:$072C, Link's fraction $03D6) reported when its frame
            // is done ($D545), a component of its own (WIDE-PARITY).
            HackOption {
                key: "smooth_scroll",
                label: "Smooth scrolling (from game RAM)",
                label_fr: "Défilement lissé (RAM du jeu)",
                bit: 3,
                default: false,
            },
            // An enemy of the level list in a margin drawn but not run until it reaches the
            // original screen (the generators, items and elevators always run).
            HackOption {
                key: "margin_freeze",
                label: "Enemies asleep in the margins",
                label_fr: "Ennemis figés dans les marges",
                bit: 5,
                default: false,
            },
            // The asleep enemies drawn in grey (`$5101 + 4n` bit 0).
            HackOption {
                key: "margin_freeze_tint",
                label: "Asleep enemies in grey",
                label_fr: "Ennemis figés en gris",
                bit: 6,
                default: false,
            },
            // Link's flying blade and flame kept to the original screen, as in the game; off,
            // they fly on into the margins and hit the enemies there.
            HackOption {
                key: "link_attacks_4_3",
                label: "Link's attacks limited to 4:3",
                label_fr: "Attaques de Link limitées au 4:3",
                bit: 7,
                default: false,
            },
            // The enemies the game makes at an edge of the screen (Mobys, Moblins, Tinsuits, Mau
            // and Ra heads) come in from the wide picture's edge; off, from the screen's.
            HackOption {
                key: "margin_edge_spawns",
                label: "Enemy generators pushed to the widescreen edge",
                label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
                bit: 8,
                default: true,
            },
        ],
        // The world map's redraw is its pack's (states section: $0736 05 -> 02).
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies and the world map past the edges.
        advanced: true,
        // The pack's code runs in the execution zone ($2000-$3FFF, instruction fetches only),
        // open from power-on (the hack does not unlock the extension itself): no address the
        // game or a ROM hack of it uses, the PRG window and $6000 left alone.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the main loop waits for a game mode that loads an area.
        idle_loop: Some((0xC010, 0xC01A)),
    },
    BuiltinPatch {
        name: ZELDA2_EUROPE,
        game: "Zelda II",
        rom_name: "Zelda II - The Adventure of Link (Europe)",
        source_crc: 0x47FD_88CF,
        // The USA hack built for the European code (`z2pack`, `tools/build.py`: the same source,
        // the game's moved addresses for this build; a PAL pack).
        bps: include_bytes!("../patches/zelda2-europe-widescreen.zxpk"),
        pack_file: "",
        options: ZELDA2_OPTIONS,
        // The world map's redraw is its pack's (states section: $0736 05 -> 02).
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies and the world map
        // past the edges.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the main loop waits for a game mode that loads an area.
        idle_loop: Some((0xC010, 0xC01A)),
    },
    BuiltinPatch {
        name: ZELDA2_EUROPE_REV1,
        game: "Zelda II",
        rom_name: "Zelda II - The Adventure of Link (Europe) (Rev 1)",
        source_crc: 0x97D5_2C06,
        // The USA hack built for the European code (`z2pack`, `tools/build.py`: the same source,
        // the game's moved addresses for this build; a PAL pack); the pack of the Europe build: this revision has the same code where the hack hooks it.
        bps: include_bytes!("../patches/zelda2-europe-widescreen.zxpk"),
        pack_file: "",
        options: ZELDA2_OPTIONS,
        // The world map's redraw is its pack's (states section: $0736 05 -> 02).
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies and the world map
        // past the edges.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the main loop waits for a game mode that loads an area.
        idle_loop: Some((0xC010, 0xC01A)),
    },
    BuiltinPatch {
        name: ZELDA2_EUROPE_REV2,
        game: "Zelda II",
        rom_name: "Zelda II - The Adventure of Link (Europe) (Rev 2)",
        source_crc: 0x47B6_A39F,
        // The USA hack built for the European code (`z2pack`, `tools/build.py`: the same source,
        // the game's moved addresses for this build; a PAL pack).
        bps: include_bytes!("../patches/zelda2-europe-rev2-widescreen.zxpk"),
        pack_file: "",
        options: ZELDA2_OPTIONS,
        // The world map's redraw is its pack's (states section: $0736 05 -> 02).
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies and the world map
        // past the edges.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the main loop waits for a game mode that loads an area.
        idle_loop: Some((0xC010, 0xC01A)),
    },
    BuiltinPatch {
        name: ZELDA2_USA_MMC5,
        game: "Zelda II",
        rom_name: "Zelda II - The Adventure of Link (USA) (MMC5 patch)",
        source_crc: 0x7D3A_2AEF,
        // The USA hack for the ROM hack that moves the game to MMC5 (512 KiB, its fixed bank left
        // at bank 7): the USA's code and addresses, its places counted from the start (`z2pack`,
        // `tools/build.py`); its translations take it by their signatures.
        bps: include_bytes!("../patches/zelda2-usa-mmc5-widescreen.zxpk"),
        pack_file: "",
        options: ZELDA2_OPTIONS,
        // The world map's redraw is its pack's (states section: $0736 05 -> 02).
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the MMC5 keeps $5000-$5FFF, the extension is at $3000-$3FFF.
        zone_data: true,
        idle_loop: Some((0xC010, 0xC01A)),
    },
    BuiltinPatch {
        name: MEGAMAN2_USA,
        game: "Mega Man 2",
        rom_name: "Mega Man 2 (USA)",
        source_crc: 0x0FCF_C04D,
        // A hack pack (see `crate::hack_pack`): the code in the extension's execution zone at
        // $2000, the hooks checked and applied by the core; the ROM keeps its size. "Invincible"
        // a component of its own.
        bps: &[],
        pack_file: "megaman2-usa-widescreen.zxpk",
        options: MEGAMAN2_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // No room in the game for code that would unlock the extension: the pack's code runs in
        // the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Its code reaches the extension at $3000-$3FFF: an MMC5 conversion keeps $5000-$5FFF.
        zone_data: true,
        // The frame's wait: LDA $1D / BEQ (the NMI sets $1D).
        idle_loop: Some((0xC08E, 0xC091)),
    },
    BuiltinPatch {
        name: MEGAMAN2_EUROPE,
        game: "Mega Man 2",
        rom_name: "Mega Man 2 (Europe)",
        source_crc: 0xA663_8CBA,
        // The USA pack built from the European ROM, PAL (`mm2wide`, `tools/build.py --pack`): its
        // code is the same where the hack hooks and calls, its stage layouts too.
        bps: &[],
        pack_file: "megaman2-europe-widescreen.zxpk",
        options: MEGAMAN2_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Its code reaches the extension at $3000-$3FFF: an MMC5 conversion keeps $5000-$5FFF.
        zone_data: true,
        // The frame's wait, at the same place.
        idle_loop: Some((0xC08E, 0xC091)),
    },
    BuiltinPatch {
        name: ROCKMAN2_JAPAN,
        game: "Mega Man 2",
        rom_name: "Rockman 2 - Dr. Wily no Nazo (Japan)",
        source_crc: 0x6150_517C,
        // The USA hack built for the Japanese code (`mm2wide`, `tools/build.py --pack`, -D JAPAN:
        // its fixed bank's places moved; banks 11 and 14, the RAM and the stage layouts as the
        // USA's).
        bps: &[],
        pack_file: "rockman2-japan-widescreen.zxpk",
        options: MEGAMAN2_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Its code reaches the extension at $3000-$3FFF: an MMC5 conversion keeps $5000-$5FFF.
        zone_data: true,
        // The frame's wait, at the same place.
        idle_loop: Some((0xC08E, 0xC091)),
    },
    BuiltinPatch {
        name: SMB1_WORLD,
        game: "Super Mario Bros.",
        rom_name: "Super Mario Bros. (World)",
        source_crc: 0xD445_F698,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in three groups (the sprites, the enemies in the margins, the
        // level select); "Invincible" a component of its own (`smb1wide`, `tools/build.py
        // --pack`). The PlayChoice-10 ROM's data is the same.
        bps: &[],
        pack_file: "smb1-world-widescreen.zxpk",
        options: SMB1_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen fantôme (lot WIDE-PARITY): 8 KiB of code in the zone, the extension at
        // $5000-$5FFF (the pack's code outgrew the 4 KiB of widescreen MMC5).
        zone_data: false,
        // Everything runs in the NMI; the main loop is a JMP to itself.
        idle_loop: Some((0x8057, 0x8059)),
    },
    BuiltinPatch {
        name: SMB2_USA,
        game: "Super Mario Bros. 2",
        rom_name: "Super Mario Bros. 2 (USA)",
        source_crc: 0x57AC_67AF,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, its hooks checked
        // and applied by the core (`smb2wide`, `tools/build.py --pack`); the margin decoder
        // draws the background.
        bps: &[],
        pack_file: "smb2-usa-widescreen.zxpk",
        options: SMB2_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen fantôme: 8 KiB of code in the zone, the extension at $5000-$5FFF.
        zone_data: false,
        // The frame's wait (WaitForNMILoop, LDA NMIWaitFlag / BPL).
        idle_loop: Some((0xEABD, 0xEAC0)),
    },
    BuiltinPatch {
        name: SMB2_USA_REV1,
        game: "Super Mario Bros. 2",
        rom_name: "Super Mario Bros. 2 (USA) (Rev 1)",
        source_crc: 0xCA59_4ACE,
        // The PRG0 hack built for the Rev 1's code (`smb2wide`, -D REV1: some of its code a few
        // bytes later; the same RAM).
        bps: &[],
        pack_file: "smb2-usa-rev1-widescreen.zxpk",
        options: SMB2_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        // The frame's wait (WaitForNMILoop), 6 bytes later than the PRG0's.
        idle_loop: Some((0xEAC3, 0xEAC6)),
    },
    BuiltinPatch {
        name: SMB1_EUROPE,
        game: "Super Mario Bros.",
        rom_name: "Super Mario Bros. (Europe)",
        source_crc: 0x9A2D_B086,
        // The World hack built for the European code (`smb1wide`, -D EUROPE: most of its code from
        // $C905 on 6 to 8 bytes later, some 56 earlier; the same RAM), PAL.
        bps: &[],
        pack_file: "smb1-europe-widescreen.zxpk",
        options: SMB1_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen fantôme (lot WIDE-PARITY), as the World's: 8 KiB of code in the zone, the
        // extension at $5000-$5FFF.
        zone_data: false,
        // Everything runs in the NMI; the main loop is a JMP to itself.
        idle_loop: Some((0x8057, 0x8059)),
    },
    BuiltinPatch {
        name: SMB1_EUROPE_NTSC,
        game: "Super Mario Bros.",
        rom_name: "Super Mario Bros. (Europe)",
        source_crc: 0x9A2D_B086,
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC, taken by their signatures
        // (`smb1wide`, `tools/build.py --pack <out> --ntsc`).
        bps: &[],
        pack_file: "smb1-europe-ntsc-widescreen.zxpk",
        options: SMB1_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen fantôme (lot WIDE-PARITY), as the World's: 8 KiB of code in the zone, the
        // extension at $5000-$5FFF.
        zone_data: false,
        // Everything runs in the NMI; the main loop is a JMP to itself.
        idle_loop: Some((0x8057, 0x8059)),
    },
    BuiltinPatch {
        name: NG3_USA,
        game: "Ninja Gaiden III",
        rom_name: "Ninja Gaiden III - The Ancient Ship of Doom (USA)",
        source_crc: 0x902E_3168,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the objects in the margins, the enemy list's);
        // the ROM keeps its size (`ng3wide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "ng3-usa-widescreen.zxpk",
        options: NG3_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait in bank 4: BIT $15 / BPL (the NMI sets $15).
        idle_loop: Some((0x9A87, 0x9A8A)),
    },
    BuiltinPatch {
        name: NG3_JAPAN,
        game: "Ninja Gaiden III",
        rom_name: "Ninja Ryuuken Den III - Yomi no Hakobune (Japan)",
        source_crc: 0x2F2E_30F7,
        // The USA hack built for the Japanese code (`ng3wide`, -D JAPAN: the same code and RAM,
        // moved by a few bytes).
        bps: &[],
        pack_file: "ng3-japan-widescreen.zxpk",
        options: NG3_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait in bank 4: BIT $15 / BPL (the NMI sets $15).
        idle_loop: Some((0x9A77, 0x9A7A)),
    },
    BuiltinPatch {
        name: SMB3_USA,
        game: "Super Mario Bros. 3",
        rom_name: "Super Mario Bros. 3 (USA) (Rev 1)",
        source_crc: 0x2E63_01ED,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in three groups (the objects' sprites, the enemies in the
        // margins, Mario in the margins); the level select and "Invincible" components of their
        // own, without code (`smb3wide`, `tools/build.py --pack`). The first revision takes it
        // by its bytes.
        bps: &[],
        pack_file: "smb3-usa-rev1-widescreen.zxpk",
        options: SMB3_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // GraphicsBuf_Prep_And_WaitVSync: LDA VBlank_Tick / BPL, until the NMI counts it down.
        idle_loop: Some((0x96FB, 0x96FE)),
    },
    BuiltinPatch {
        name: SMB3_JAPAN_REV1,
        game: "Super Mario Bros. 3",
        rom_name: "Super Mario Bros. 3 (Japan) (Rev 1)",
        source_crc: 0x52E2_B5E0,
        // The USA hack built for the Japanese code (`smb3wide`, -D JAPAN: the end of the frame's
        // work 15 bytes earlier, Mario's screen limit 23; the same RAM and level data).
        bps: &[],
        pack_file: "smb3-japan-rev1-widescreen.zxpk",
        options: SMB3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, 15 bytes earlier.
        idle_loop: Some((0x96EC, 0x96EF)),
    },
    BuiltinPatch {
        name: SMB3_JAPAN,
        game: "Super Mario Bros. 3",
        rom_name: "Super Mario Bros. 3 (Japan)",
        source_crc: 0xE7DD_FEE3,
        // The Japanese pack with the first revision's title screen (its 1P/2P menu 39 bytes
        // earlier: the level select's place).
        bps: &[],
        pack_file: "smb3-japan-widescreen.zxpk",
        options: SMB3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, 15 bytes earlier.
        idle_loop: Some((0x96EC, 0x96EF)),
    },
    BuiltinPatch {
        name: SMB3_EUROPE,
        game: "Super Mario Bros. 3",
        rom_name: "Super Mario Bros. 3 (Europe)",
        source_crc: 0x1ED5_C801,
        // The USA hack built for the European code (`smb3wide`, -D EUROPE: the end of the frame's
        // work and Mario's screen limit 7 bytes earlier), PAL.
        bps: &[],
        pack_file: "smb3-europe-widescreen.zxpk",
        options: SMB3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, 7 bytes earlier.
        idle_loop: Some((0x96F4, 0x96F7)),
    },
    BuiltinPatch {
        name: SMB3_EUROPE_NTSC,
        game: "Super Mario Bros. 3",
        rom_name: "Super Mario Bros. 3 (Europe)",
        source_crc: 0x1ED5_C801,
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC, taken by their signatures
        // (`smb3wide`, `tools/build.py --pack <out> --ntsc`).
        bps: &[],
        pack_file: "smb3-europe-ntsc-widescreen.zxpk",
        options: SMB3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, 7 bytes earlier.
        idle_loop: Some((0x96F4, 0x96F7)),
    },
    BuiltinPatch {
        name: SMB3MIX,
        game: "Super Mario Bros. 3Mix",
        rom_name: "Super Mario Bros. 3Mix (rev2B)",
        // Super Mario Bros. 3 (USA) with the hack's PRG0 patch (smb3mix-rev2B-prg0.ips).
        source_crc: 0xD698_5B26,
        // The SMB3 hack pack at 3Mix's places (`smb3mixwide`, `tools/build.py --pack`): 3Mix is
        // the SMB3 disassembly reassembled with its changes, its RAM moved; its level commands
        // wait for the game's own column, its slots 5 and 6 stay the game's.
        bps: &[],
        pack_file: "smb3mix-widescreen.zxpk",
        options: SMB3MIX_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // GraphicsBuf_Prep_And_WaitVSync's wait, in bank 62 ($1AC before SMB3's).
        idle_loop: Some((0x954F, 0x9552)),
    },
    BuiltinPatch {
        name: CASTLEVANIA_USA,
        game: "Castlevania",
        rom_name: "Castlevania (USA)",
        source_crc: 0x0AC1_AA8F,
        // A hack pack (see `crate::hack_pack`): the code in the extension's memory, the hooks
        // checked and applied by the core; the ROM keeps its size.
        // "Invincible" a component of its own (the level selector needs the hack's code: it stays
        // with the widescreen).
        bps: &[],
        pack_file: "castlevania-usa-widescreen.zxpk",
        options: CASTLEVANIA_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // No room in the game for code that would unlock the extension: the pack's code is open
        // in the window from power-on (2 KiB: the window stops at $5FFF, as the hack's own code
        // did).
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the main loop stirs the random number.
        idle_loop: Some((0xC030, 0xC03E)),
    },
    BuiltinPatch {
        name: CASTLEVANIA_USA_REV1,
        game: "Castlevania",
        rom_name: "Castlevania (USA) (Rev 1)",
        source_crc: 0xB668_C7FC,
        // A hack pack (see `crate::hack_pack`): the code in the extension's memory, the hooks
        // checked and applied by the core; the ROM keeps its size.
        // "Invincible" a component of its own (the level selector needs the hack's code: it stays
        // with the widescreen).
        bps: &[],
        pack_file: "castlevania-usa-rev1-widescreen.zxpk",
        options: CASTLEVANIA_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // No room in the game for code that would unlock the extension: the pack's code is open
        // in the window from power-on (2 KiB: the window stops at $5FFF, as the hack's own code
        // did).
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the main loop stirs the random number.
        idle_loop: Some((0xC030, 0xC03E)),
    },
    BuiltinPatch {
        name: CASTLEVANIA_EUROPE,
        game: "Castlevania",
        rom_name: "Castlevania (Europe)",
        source_crc: 0xA935_27E2,
        // The USA hack built for the European code (`cvwide`, `tools/build.py --pack`: the same
        // source, the game's moved addresses for this build; the USA builds' data banks and RAM;
        // a PAL pack).
        bps: &[],
        pack_file: "castlevania-europe-widescreen.zxpk",
        options: CASTLEVANIA_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The Rev 1's main loop, at the same place.
        idle_loop: Some((0xC030, 0xC03E)),
    },
    BuiltinPatch {
        name: CASTLEVANIA_EUROPE_NTSC,
        game: "Castlevania",
        rom_name: "Castlevania (Europe)",
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC (most of its dumps, translations and
        // ROM hacks), taken by their signatures.
        source_crc: 0xA935_27E2,
        // The European pack as an NTSC one (`cvwide`, `tools/build.py --pack <out> --ntsc`).
        bps: &[],
        pack_file: "castlevania-europe-ntsc-widescreen.zxpk",
        options: CASTLEVANIA_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        idle_loop: Some((0xC030, 0xC03E)),
    },
    BuiltinPatch {
        name: CASTLEVANIA_PC10,
        game: "Castlevania",
        rom_name: "Castlevania (PlayChoice-10)",
        source_crc: 0xCD65_49EA,
        // The USA hack built for the PlayChoice-10 code (`cvwide`, `tools/build.py --pack`,
        // -D PC10: the base build's code rebuilt, its routines moved; the same data banks, RAM
        // and states).
        bps: &[],
        pack_file: "castlevania-pc10-widescreen.zxpk",
        options: CASTLEVANIA_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The base build's main loop, at the same place.
        idle_loop: Some((0xC030, 0xC03E)),
    },
    BuiltinPatch {
        name: AKUMAJOU_DRACULA_JAPAN,
        game: "Castlevania",
        rom_name: "Akumajou Dracula (Japan)",
        source_crc: 0xA0F9_9BB8,
        // The USA hack built for the Japanese code (`cvwide`, `tools/build.py --pack`, -D JAPAN:
        // its moved addresses, its shorter state dispatch, a hit's damage from its table; the
        // same RAM and states).
        bps: &[],
        pack_file: "akumajou-dracula-japan-widescreen.zxpk",
        options: CASTLEVANIA_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Its main loop, which stirs the random number.
        idle_loop: Some((0xC056, 0xC064)),
    },
    BuiltinPatch {
        name: ADVENTURE_ISLAND_USA,
        game: "Adventure Island",
        rom_name: "Adventure Island (USA)",
        source_crc: 0xF8A7_13BE,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in groups (the sprites, the ghosts and the objects alive in the
        // margins, the previews, and the three aids, which need the hack's code; `aiwide`,
        // `tools/build.py --pack`).
        bps: &[],
        pack_file: "adventure-island-usa-widescreen.zxpk",
        options: ADVENTURE_ISLAND_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the sprites and objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI: LDA $0B / BNE.
        idle_loop: Some((0xB759, 0xB75C)),
    },
    BuiltinPatch {
        name: ADVENTURE_ISLAND_EUROPE,
        game: "Adventure Island",
        rom_name: "Adventure Island Classic (Europe)",
        source_crc: 0x8686_7830,
        // The same pack for PAL: the European code is the same at the same places.
        bps: &[],
        pack_file: "adventure-island-europe-widescreen.zxpk",
        options: ADVENTURE_ISLAND_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the sprites and objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI: LDA $0B / BNE.
        idle_loop: Some((0xB759, 0xB75C)),
    },
    BuiltinPatch {
        name: ADVENTURE_ISLAND_JAPAN,
        game: "Adventure Island",
        rom_name: "Takahashi Meijin no Bouken-jima (Japan)",
        source_crc: 0x6A45_7A43,
        // The USA hack built for the Japanese code (`aiwide`, -D JAPAN: the same code and RAM,
        // moved).
        bps: &[],
        pack_file: "adventure-island-japan-widescreen.zxpk",
        options: ADVENTURE_ISLAND_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the sprites and objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI: LDA $0B / BNE.
        idle_loop: Some((0xB6ED, 0xB6F0)),
    },
    BuiltinPatch {
        name: ADVENTURE_ISLAND_KIDDY_SUN,
        game: "Adventure Island",
        rom_name: "Kiddy Sun in Fantasia (Asia)",
        source_crc: 0x6230_20FB,
        // The Japanese pack but for the NMI's place (4 bytes earlier) and the level selector, its
        // title screen being its own (`aiwide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "adventure-island-kiddy-sun-widescreen.zxpk",
        options: ADVENTURE_ISLAND_KIDDY_SUN_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the sprites and objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI: LDA $0B / BNE.
        idle_loop: Some((0xB6ED, 0xB6F0)),
    },
    BuiltinPatch {
        name: EXCITEBIKE,
        game: "Excitebike",
        rom_name: "Excitebike (Japan, USA) (En)",
        source_crc: 0x49AE_B3A6,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the settings, the riders in the margins) and the
        // smooth scrolling's component; the game's 16 KiB as they are (NROM mirrors them; `excitebikewide`, `tools/build.py
        // --pack`).
        bps: &[],
        pack_file: "excitebike-widescreen.zxpk",
        options: EXCITEBIKE_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the riders.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the main loop draws random numbers while it waits:
        // JSR $D326 / LDA $48 / BMI / BEQ.
        idle_loop: Some((0xC1D8, 0xC1E0)),
    },
    BuiltinPatch {
        name: EXCITEBIKE_EUROPE,
        game: "Excitebike",
        rom_name: "Excitebike (Europe)",
        source_crc: 0x8A0C_7337,
        // The same pack for PAL: the European code is the same at the same places, but its race
        // loop calls the riders' drawing six bytes earlier (the pack's hook there).
        bps: &[],
        pack_file: "excitebike-europe-widescreen.zxpk",
        options: EXCITEBIKE_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the riders.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the main loop draws random numbers while it waits:
        // JSR $D326 / LDA $48 / BMI / BEQ.
        idle_loop: Some((0xC1D8, 0xC1E0)),
    },
    BuiltinPatch {
        name: FINAL_FANTASY_USA,
        game: "Final Fantasy",
        rom_name: "Final Fantasy (USA)",
        source_crc: 0xCEBD_2A31,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the people and vehicles in the
        // margins); the ROM keeps its size (`ff1wide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "final-fantasy-usa-widescreen.zxpk",
        options: FINAL_FANTASY_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the people and vehicles.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The wait for the NMI: JMP to itself, the NMI returning to the wait's caller.
        idle_loop: Some((0xFEBB, 0xFEBD)),
    },
    BuiltinPatch {
        name: FINAL_FANTASY_JAPAN,
        game: "Final Fantasy",
        rom_name: "Final Fantasy (Japan)",
        source_crc: 0x466E_FDC2,
        // The USA hack built for the Japanese code, which its Rev 1 takes too: the same code and
        // RAM, the fixed bank's at other places (`ff1wide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "final-fantasy-japan-widescreen.zxpk",
        options: FINAL_FANTASY_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the people and vehicles.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The wait for the NMI: JMP to itself, the NMI returning to the wait's caller.
        idle_loop: Some((0xFEEE, 0xFEF0)),
    },
    BuiltinPatch {
        name: METALFORCE_KOREA,
        game: "Metal Force",
        rom_name: "Metal Force (Korea) (Unl)",
        source_crc: 0xEC6D_910E,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the enemies in the margins); the ROM
        // keeps its size. "Invincible", the level select and the smooth scrolling components of
        // their own (`metalforcewide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "metalforce-korea-widescreen.zxpk",
        options: &[
            // Testing aids: left / right on the mission screen pick the mission; no damage (pits
            // still kill).
            HackOption {
                key: "level_select",
                label: "Level select (left / right on the mission screen)",
                label_fr: "Sélecteur de niveau (gauche / droite sur l'écran de mission)",
                bit: 0,
                default: false,
            },
            HackOption {
                key: "invincible",
                label: "Invincible",
                label_fr: "Invincible",
                bit: 1,
                default: false,
            },
            // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
            HackOption {
                key: "no_slowdown",
                label: "No slowdown",
                label_fr: "Sans ralentissements",
                bit: 2,
                default: true,
            },
            // The camera ($35:$34 plus the shake $3A) reported after the game's frame, a
            // component of its own (WIDE-PARITY).
            HackOption {
                key: "smooth_scroll",
                label: "Smooth scrolling (from game RAM)",
                label_fr: "Défilement lissé (RAM du jeu)",
                bit: 3,
                default: false,
            },
            // The common margin options: enemies spawn, live and show in the margins; asleep
            // there (drawn, not run) until the original spawn window, in grey.
            HackOption {
                key: "margin_enemies",
                label: "Enemies in the margins",
                label_fr: "Ennemis dans les marges",
                bit: 4,
                default: true,
            },
            HackOption {
                key: "margin_freeze",
                label: "Enemies asleep in the margins",
                label_fr: "Ennemis figés dans les marges",
                bit: 5,
                default: false,
            },
            HackOption {
                key: "margin_freeze_tint",
                label: "Asleep enemies in grey",
                label_fr: "Ennemis figés en gris",
                bit: 6,
                default: false,
            },
            // The shots kept to the original screen, as in the game; off, the player's (and the
            // enemies') live within the wide view and hit the enemies of the margins.
            HackOption {
                key: "player_attacks_4_3",
                label: "Player's attacks limited to 4:3",
                label_fr: "Attaques du joueur limitées au 4:3",
                bit: 7,
                default: false,
            },
            // The flyers set off at the wide view's edge, as the original's at its screen's.
            HackOption {
                key: "margin_edge_spawns",
                label: "Enemy generators pushed to the widescreen edge",
                label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
                bit: 8,
                default: true,
            },
            // A spawn in a margin leaves one of the six enemy slots free, and waits for one
            // when it cannot, so the enemies the original screen needs always find theirs.
            HackOption {
                key: "margin_reserve",
                label: "A slot kept for the game's enemies",
                label_fr: "Une case gardée pour les ennemis du jeu",
                bit: 9,
                default: true,
            },
        ],
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // Everything runs in the NMI; the reset ends in a JMP to itself.
        idle_loop: Some((0xFFC3, 0xFFC5)),
    },
    BuiltinPatch {
        name: BLASTERMASTER_USA,
        game: "Blaster Master",
        rom_name: "Blaster Master (USA)",
        source_crc: 0x3F0F_D764,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in groups (the sprites, the enemies in the margins, and the two
        // aids, which need the hack's code; `blastermasterwide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "blastermaster-usa-widescreen.zxpk",
        options: BLASTERMASTER_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: BIT $12 / BMI, until the NMI clears it.
        idle_loop: Some((0xE93A, 0xE93D)),
    },
    BuiltinPatch {
        name: BLASTERMASTER_JAPAN,
        game: "Blaster Master",
        rom_name: "Chou-Wakusei Senki MetaFight (Japan)",
        source_crc: 0x039B_4A9C,
        // The USA hack built for the Japanese code (`blastermasterwide`, -D JAPAN: the same RAM
        // and routines, the code laid out otherwise; it starts a game otherwise: no level
        // selector).
        bps: &[],
        pack_file: "blastermaster-japan-widescreen.zxpk",
        options: BLASTERMASTER_OTHER_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: BIT $12 / BMI, until the NMI clears it.
        idle_loop: Some((0xF2BB, 0xF2BE)),
    },
    BuiltinPatch {
        name: BLASTERMASTER_EUROPE,
        game: "Blaster Master",
        rom_name: "Blaster Master (Europe)",
        source_crc: 0x8106_E694,
        // The USA hack built for the European code (`blastermasterwide`, -D EUROPE, as the
        // Japanese one), PAL.
        bps: &[],
        pack_file: "blastermaster-europe-widescreen.zxpk",
        options: BLASTERMASTER_OTHER_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: BIT $12 / BMI, until the NMI clears it.
        idle_loop: Some((0xF66E, 0xF671)),
    },
    BuiltinPatch {
        name: BLASTERMASTER_EUROPE_NTSC,
        game: "Blaster Master",
        rom_name: "Blaster Master (Europe)",
        source_crc: 0x8106_E694,
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC, taken by their signatures
        // (`blastermasterwide`, `tools/build.py --pack <out> --ntsc`).
        bps: &[],
        pack_file: "blastermaster-europe-ntsc-widescreen.zxpk",
        options: BLASTERMASTER_OTHER_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: BIT $12 / BMI, until the NMI clears it.
        idle_loop: Some((0xF66E, 0xF671)),
    },
    BuiltinPatch {
        name: METROID_USA,
        game: "Metroid",
        rom_name: "Metroid (USA)",
        source_crc: 0x7008_0810,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in groups (the sprites, the enemies, the doors and items, the
        // previews, and the two aids, which need the hack's code; `metroidwide`, `tools/build.py
        // --pack`).
        bps: &[],
        pack_file: "metroid-usa-widescreen.zxpk",
        options: METROID_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait: TAY / LDA $1A / BNE / JMP (the NMI sets $1A).
        idle_loop: Some((0xC0CB, 0xC0D2)),
    },
    BuiltinPatch {
        name: METROID_EUROPE,
        game: "Metroid",
        rom_name: "Metroid (Europe)",
        source_crc: 0x7751_588D,
        // The same pack for PAL: the European code is the same at the same places.
        bps: &[],
        pack_file: "metroid-europe-widescreen.zxpk",
        options: METROID_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait: TAY / LDA $1A / BNE / JMP (the NMI sets $1A).
        idle_loop: Some((0xC0CB, 0xC0D2)),
    },
    BuiltinPatch {
        name: MEGAMAN1_USA,
        game: "Mega Man",
        rom_name: "Mega Man (USA)",
        source_crc: 0x6EE4_BB0A,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core, in two groups (the sprites, the enemies in the margins);
        // "Invincible" a component of its own (`mm1wide`, `tools/build.py --pack`). It takes
        // Rockman (Japan), whose code is the USA's where the hack hooks and calls, by its
        // signatures; UxROM, MMC3, MMC5 and GxROM conversions too.
        bps: &[],
        pack_file: "megaman1-usa-widescreen.zxpk",
        options: MEGAMAN1_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: LDA $1F / BEQ, until the NMI sets it.
        idle_loop: Some((0xC02B, 0xC02E)),
    },
    BuiltinPatch {
        name: MEGAMAN1_EUROPE,
        game: "Mega Man",
        rom_name: "Mega Man (Europe)",
        source_crc: 0x9447_6A70,
        // The USA hack built for the European code (`mm1wide`, `tools/build.py --pack`,
        // -D EUROPE: its fixed bank's hooks 6 bytes further; the same routines and RAM), PAL.
        bps: &[],
        pack_file: "megaman1-europe-widescreen.zxpk",
        options: MEGAMAN1_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait, at the same place.
        idle_loop: Some((0xC02B, 0xC02E)),
    },
    BuiltinPatch {
        name: MEGAMAN1_EUROPE_NTSC,
        game: "Mega Man",
        rom_name: "Mega Man (Europe)",
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC, taken by their signatures.
        source_crc: 0x9447_6A70,
        // The European pack as an NTSC one (`mm1wide`, `tools/build.py --pack <out> --ntsc`).
        bps: &[],
        pack_file: "megaman1-europe-ntsc-widescreen.zxpk",
        options: MEGAMAN1_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        idle_loop: Some((0xC02B, 0xC02E)),
    },
    BuiltinPatch {
        name: MEGAMAN3_USA,
        game: "Mega Man 3",
        rom_name: "Mega Man 3 (USA)",
        source_crc: 0x603A_AA57,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the enemies in the margins);
        // "Invincible" a component of its own (`mm3wide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "megaman3-usa-widescreen.zxpk",
        options: MEGAMAN3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait for a task to wake (the NMI wakes them).
        idle_loop: Some((0xFEAD, 0xFEC2)),
    },
    BuiltinPatch {
        name: ROCKMAN3_JAPAN,
        game: "Mega Man 3",
        rom_name: "Rockman 3 - Dr. Wily no Saigo!? (Japan)",
        source_crc: 0xD9F1_E47C,
        // The USA hack built for the Japanese code (`mm3wide`, -D JAPAN: its sprite code
        // moved in the fixed bank; the same RAM and routines).
        bps: &[],
        pack_file: "rockman3-japan-widescreen.zxpk",
        options: MEGAMAN3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xFEAD, 0xFEC2)),
    },
    BuiltinPatch {
        name: MEGAMAN3_EUROPE,
        game: "Mega Man 3",
        rom_name: "Mega Man 3 (Europe)",
        source_crc: 0x837A_3D8A,
        // The USA hack built for the European code (`mm3wide`, -D EUROPE: its sprite code
        // moved in the fixed bank), PAL.
        bps: &[],
        pack_file: "megaman3-europe-widescreen.zxpk",
        options: MEGAMAN3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xFEAD, 0xFEC2)),
    },
    BuiltinPatch {
        name: MEGAMAN3_EUROPE_NTSC,
        game: "Mega Man 3",
        rom_name: "Mega Man 3 (Europe)",
        source_crc: 0x837A_3D8A,
        // The European pack as an NTSC one, for the ROMs of that code whose header says NTSC,
        // taken by their signatures (its PAL entry above takes the CRC first).
        bps: &[],
        pack_file: "megaman3-europe-ntsc-widescreen.zxpk",
        options: MEGAMAN3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xFEAD, 0xFEC2)),
    },
    BuiltinPatch {
        name: MEGAMAN3_EUROPE_REV1,
        game: "Mega Man 3",
        rom_name: "Mega Man 3 (Europe) (Rev 1)",
        source_crc: 0x0013_88B3,
        // The USA hack built for the code of the European Rev 1 (`mm3wide`, -D EUROPE_REV1:
        // its sprite code and the hiding of the rest of OAM moved), PAL.
        bps: &[],
        pack_file: "megaman3-europe-rev1-widescreen.zxpk",
        options: MEGAMAN3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xFEAD, 0xFEC2)),
    },
    BuiltinPatch {
        name: MEGAMAN3_EUROPE_REV1_NTSC,
        game: "Mega Man 3",
        rom_name: "Mega Man 3 (Europe) (Rev 1)",
        source_crc: 0x0013_88B3,
        // The Rev 1's pack as an NTSC one, for the ROMs of that code whose header says NTSC.
        bps: &[],
        pack_file: "megaman3-europe-rev1-ntsc-widescreen.zxpk",
        options: MEGAMAN3_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xFEAD, 0xFEC2)),
    },
    BuiltinPatch {
        name: MEGAMAN4_USA,
        game: "Mega Man 4",
        rom_name: "Mega Man 4 (USA)",
        source_crc: 0x2BC6_7AA8,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the enemies in the margins);
        // "Invincible" a component of its own (`mm4wide`, `tools/build.py --pack`). Rockman 4
        // (Japan), whose code is the USA's where the hack hooks and calls, takes it by its
        // signatures.
        bps: &[],
        pack_file: "megaman4-usa-widescreen.zxpk",
        options: MEGAMAN4_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait for a task to wake (the NMI wakes them).
        idle_loop: Some((0xFEA8, 0xFEBC)),
    },
    BuiltinPatch {
        name: MEGAMAN4_USA_REV1,
        game: "Mega Man 4",
        rom_name: "Mega Man 4 (USA) (Rev 1)",
        source_crc: 0x18A2_E74F,
        // A hack pack (see `crate::hack_pack`): the code in the extension's memory, the hooks
        // checked and applied by the core; "Invincible" a component of its own.
        // The pack of Mega Man 4 (USA): its hooks find their bytes in this revision too.
        bps: &[],
        pack_file: "megaman4-usa-widescreen.zxpk",
        options: MEGAMAN4_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait for a task to wake (the NMI wakes them).
        idle_loop: Some((0xFEA8, 0xFEBC)),
    },
    BuiltinPatch {
        name: MEGAMAN4_EUROPE,
        game: "Mega Man 4",
        rom_name: "Mega Man 4 (Europe)",
        source_crc: 0x1B93_2BEA,
        // The USA pack built from the European ROM, PAL (`mm4wide`, `tools/build.py --pack`): its
        // code is the same where the hack hooks and calls.
        bps: &[],
        pack_file: "megaman4-europe-widescreen.zxpk",
        options: MEGAMAN4_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xFEA8, 0xFEBC)),
    },
    BuiltinPatch {
        name: MEGAMAN5_USA,
        game: "Mega Man 5",
        rom_name: "Mega Man 5 (USA)",
        source_crc: 0x3EDC_F7E8,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the enemies in the margins);
        // "Invincible" a component of its own (`mm5wide`, `tools/build.py --pack`). Rockman 5
        // (Japan), whose code is the USA's where the hack hooks and calls, takes it by its
        // signatures.
        bps: &[],
        pack_file: "megaman5-usa-widescreen.zxpk",
        options: MEGAMAN5_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait for a task to wake (the NMI wakes them).
        idle_loop: Some((0xFEAE, 0xFEC3)),
    },
    BuiltinPatch {
        name: MEGAMAN5_EUROPE,
        game: "Mega Man 5",
        rom_name: "Mega Man 5 (Europe)",
        source_crc: 0xA4DC_F72E,
        // The USA hack built for the European code (`mm5wide`, -D EUROPE: its fixed banks' code
        // 2 bytes earlier from $C100; the same RAM and stage data), PAL.
        bps: &[],
        pack_file: "megaman5-europe-widescreen.zxpk",
        options: MEGAMAN5_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xFEAE, 0xFEC3)),
    },
    BuiltinPatch {
        name: MEGAMAN6_USA,
        game: "Mega Man 6",
        rom_name: "Mega Man 6 (USA)",
        source_crc: 0x9887_98A8,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the enemies in the margins);
        // "Invincible" a component of its own (`mm6wide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "megaman6-usa-widescreen.zxpk",
        options: MEGAMAN6_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait for the NMI (no task ready).
        idle_loop: Some((0xC581, 0xC584)),
    },
    BuiltinPatch {
        name: ROCKMAN6_JAPAN,
        game: "Mega Man 6",
        rom_name: "Rockman 6 (Japan)",
        source_crc: 0x2D66_4D99,
        // The USA hack built for the Japanese code (`mm6wide`, -D JAPAN: its fixed banks' code 4
        // bytes later from $D0D9 to $FA8A; the same RAM and stage data).
        bps: &[],
        pack_file: "rockman6-japan-widescreen.zxpk",
        options: MEGAMAN6_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xC581, 0xC584)),
    },
    BuiltinPatch {
        name: KIRBY_USA_REV1,
        game: "Kirby's Adventure",
        rom_name: "Kirby's Adventure (USA) (Rev 1)",
        source_crc: 0x5ED6_F221,
        // A hack pack (`kirbywide`, `tools/build_pack.py`) whose widescreen component is "No
        // slowdown" (its option bit read by the pack's code), as in the other games: the
        // gameplay loop's wait for the next frame ($E48C) through the pack's code, which asks for
        // 255 lines of overclock and goes on at once when the NMI already came while the frame
        // ran (the game's wait clears that count first, losing a frame). The margins are the
        // margin decoder's.
        bps: &[],
        pack_file: "kirby-usa-rev1.zxpk",
        options: KIRBY_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_zone: true,
        zone_data: false,
        // The game's wait ($C067): LDA $39 / BEQ, until the NMI counts a frame.
        idle_loop: Some((0xC070, 0xC072)),
    },
    BuiltinPatch {
        name: KIRBY_USA,
        game: "Kirby's Adventure",
        rom_name: "Kirby's Adventure (USA)",
        source_crc: 0xD779_4AFC,
        // The first USA build (PRG0): its fixed bank as the Rev 1's, banks of the aids moved. The same hack built from this build's ROM
        // (`kirbywide`, `tools/build_pack.py`: every place found by its signature).
        bps: &[],
        pack_file: "kirby-usa.zxpk",
        options: KIRBY_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_zone: true,
        zone_data: false,
        // The same wait, at the same place.
        idle_loop: Some((0xC070, 0xC072)),
    },
    BuiltinPatch {
        name: KIRBY_CANADA,
        game: "Kirby's Adventure",
        rom_name: "Kirby's Adventure (Canada)",
        source_crc: 0x3708_8EFF,
        // The Canadian build: its fixed bank's code moved a few bytes. The same hack built from this build's ROM
        // (`kirbywide`, `tools/build_pack.py`: every place found by its signature).
        bps: &[],
        pack_file: "kirby-canada.zxpk",
        options: KIRBY_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_zone: true,
        zone_data: false,
        // The same wait, at the same place.
        idle_loop: Some((0xC070, 0xC072)),
    },
    BuiltinPatch {
        name: KIRBY_JAPAN,
        game: "Kirby's Adventure",
        rom_name: "Hoshi no Kirby - Yume no Izumi no Monogatari (Japan)",
        source_crc: 0xE4A7_D436,
        // The Japanese build: its fixed bank's code moved a few bytes. The same hack built from this build's ROM
        // (`kirbywide`, `tools/build_pack.py`: every place found by its signature).
        bps: &[],
        pack_file: "kirby-japan.zxpk",
        options: KIRBY_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_zone: true,
        zone_data: false,
        // The same wait, at the same place.
        idle_loop: Some((0xC070, 0xC072)),
    },
    BuiltinPatch {
        name: KIRBY_EUROPE,
        game: "Kirby's Adventure",
        rom_name: "Kirby's Adventure (Europe)",
        source_crc: 0x2C08_8DC5,
        // The European build (PAL), which the French one takes by its signatures (the same code). The same hack built from this build's ROM
        // (`kirbywide`, `tools/build_pack.py`: every place found by its signature).
        bps: &[],
        pack_file: "kirby-europe.zxpk",
        options: KIRBY_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_zone: true,
        zone_data: false,
        // The same wait, at the same place.
        idle_loop: Some((0xC070, 0xC072)),
    },
    BuiltinPatch {
        name: KIRBY_EUROPE_NTSC,
        game: "Kirby's Adventure",
        rom_name: "Kirby's Adventure (Europe)",
        source_crc: 0x2C08_8DC5,
        // The European build's CRC, its PAL entry above taking it first: this one is for the ROMs of the
        // European code whose header says NTSC, taken by their signatures (`build_pack.py --ntsc`). The same hack built from this build's ROM
        // (`kirbywide`, `tools/build_pack.py`: every place found by its signature).
        bps: &[],
        pack_file: "kirby-europe-ntsc.zxpk",
        options: KIRBY_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_zone: true,
        zone_data: false,
        // The same wait, at the same place.
        idle_loop: Some((0xC070, 0xC072)),
    },
    BuiltinPatch {
        name: KIRBY_GERMANY,
        game: "Kirby's Adventure",
        rom_name: "Kirby's Adventure (Germany)",
        source_crc: 0x127D_76F4,
        // The German build (PAL): one of Kirby's checklists apart from the European build's. The same hack built from this build's ROM
        // (`kirbywide`, `tools/build_pack.py`: every place found by its signature).
        bps: &[],
        pack_file: "kirby-germany.zxpk",
        options: KIRBY_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_zone: true,
        zone_data: false,
        // The same wait, at the same place.
        idle_loop: Some((0xC070, 0xC072)),
    },
    BuiltinPatch {
        name: FAXANADU_USA,
        game: "Faxanadu",
        rom_name: "Faxanadu (USA)",
        source_crc: 0x57DD_23D1,
        // A hack pack of testing aids only (`faxanaduwide`, `tools/build_pack.py`): "Invincible"
        // (the routine taking the player's HP returns at once), the level select (a new game
        // starts at the temple of the town the buttons held at START pick, as a password does,
        // with a rank and an outfit made for that town) and "Infinite money" (the shops always
        // find gold enough, the purse full); their code in the execution zone. The widescreen
        // is the margin decoder's. Its signatures also take (USA) Rev 1 (the routines at the
        // same places, a far call's operands elsewhere) and the translations and hacks of both.
        bps: &[],
        pack_file: "faxanadu-usa.zxpk",
        options: FAXANADU_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The level select's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        // The frame's wait: LDA $10 / BEQ, until the NMI counts a frame.
        idle_loop: Some((0xCA29, 0xCA2B)),
    },
    BuiltinPatch {
        name: FAXANADU_EUROPE,
        game: "Faxanadu",
        rom_name: "Faxanadu (Europe)",
        source_crc: 0x76C1_61E3,
        // The (USA) pack built for the European ROM: (USA) Rev 1's code, PAL.
        bps: &[],
        pack_file: "faxanadu-europe.zxpk",
        options: FAXANADU_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xCA29, 0xCA2B)),
    },
    BuiltinPatch {
        name: FAXANADU_EUROPE_NTSC,
        game: "Faxanadu",
        rom_name: "Faxanadu (Europe)",
        source_crc: 0x76C1_61E3,
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC, taken by their signatures
        // (`tools/build_pack.py <rom> <out> --ntsc`).
        bps: &[],
        pack_file: "faxanadu-europe-ntsc.zxpk",
        options: FAXANADU_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xCA29, 0xCA2B)),
    },
    BuiltinPatch {
        name: FAXANADU_JAPAN,
        game: "Faxanadu",
        rom_name: "Faxanadu (Japan)",
        source_crc: 0xA80F_A181,
        // The (USA) pack built for the Japanese code: the same RAM and the same routines but
        // its fixed bank's far call and gold routines $C8 bytes on, a prologue before the
        // introduction, the password's stats routine elsewhere in bank 12.
        bps: &[],
        pack_file: "faxanadu-japan.zxpk",
        options: FAXANADU_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xCA29, 0xCA2B)),
    },
    BuiltinPatch {
        name: NOVA_THE_SQUIRREL,
        game: "Nova the Squirrel",
        rom_name: "Nova the Squirrel",
        source_crc: 0xFB5F_3C36,
        // An open game (NovaSquirrel, GPL-3.0): a hack pack of testing aids only, two components
        // of hooks without code (the `nova` hack folder, `build_pack.py`): "Invincible" (HurtPlayer
        // returns at once; the pits still kill) and the level select (its two tests of
        // LevelAvailable made NOPs: every level of every world, the save untouched).
        bps: include_bytes!("../patches/nova-the-squirrel.zxpk"),
        pack_file: "",
        options: NOVA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: false,
        zone_data: false,
        // WaitVblank: LDA retraces / CMP retraces / BEQ, until the NMI counts a frame.
        idle_loop: Some((0xDA59, 0xDA5B)),
    },
    BuiltinPatch {
        name: FLAPPYZAXNES,
        game: "FlappyZaxNes",
        rom_name: "FlappyZaxNes",
        source_crc: 0x0827_0EB8,
        // Zaxnes' demo game (after Flappy NES by filipemd, GPL-3.0): a hack pack, the game left as
        // it is; the code in the zone fantôme (widescreen MMC5), two hooks in two groups (the
        // margin set at the NMI's sprite DMA, the clouds shown in the margins). The game keeps its
        // 512-pixel world in the nametables, which the margins show: no decoder
        // (`flappy-src/widescreen`, `build.py`).
        bps: include_bytes!("../patches/flappyzaxnes-widescreen.zxpk"),
        pack_file: "",
        options: &[],
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // MainLoop: LDA NMIReady / BEQ, until the NMI marks a frame.
        idle_loop: Some((0x85AB, 0x85AD)),
    },
    BuiltinPatch {
        name: JRAPAT_ENGLISH,
        game: "JRA-PAT",
        rom_name: "JRA-PAT (Japan)",
        source_crc: 0xE4F4_FAFA,
        // A hack pack of one component, the English translation (`jrapaten`, `tools/build.py
        // --pack`): its hooks are the PRG-ROM bytes the translation changes (text blocks
        // rewritten or moved to free space, their calls re-pointed), applied and taken off
        // while the game runs as its option says. No code. Its signatures take the cartridge
        // packaged with the kanji ROM (Famicom Network System), whose data CRC is another.
        bps: &[],
        pack_file: "jrapat-japan-english.zxpk",
        options: JRAPAT_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: false,
        zone_data: false,
        idle_loop: None,
    },
    BuiltinPatch {
        name: SMC_ENGLISH,
        game: "Super Mario Club",
        rom_name: "Super Mario Club (Japan)",
        source_crc: 0x28AF_8896,
        // A hack pack of two components (`smcen`, `tools/build.py --pack`): the English
        // translation, its hooks the PRG-ROM bytes it changes (text blocks rewritten or moved
        // to free space, their calls re-pointed, the kanji ROM's button glyphs written as
        // text); the fast connection, two bytes of the "Connecting" animation's script
        // (`SMC_OPTIONS`). No code. Its signatures take the cartridge packaged with
        // the kanji ROM (Famicom Network System), whose data CRC is another.
        bps: &[],
        pack_file: "supermarioclub-japan-english.zxpk",
        options: SMC_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: false,
        zone_data: false,
        idle_loop: None,
    },
    BuiltinPatch {
        name: JACKIECHAN_USA,
        game: "Jackie Chan's Action Kung Fu",
        rom_name: "Jackie Chan's Action Kung Fu (USA)",
        source_crc: 0x45A4_1784,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme (widescreen MMC5),
        // the hooks checked and applied by the core; the ROM keeps its size (`jackiechanwide`,
        // `tools/build.py --pack`).
        bps: &[],
        pack_file: "jackiechan-usa-widescreen.zxpk",
        options: JACKIECHAN_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait: LDA $5B / BEQ (the NMI sets $5B).
        idle_loop: Some((0xE090, 0xE093)),
    },
    BuiltinPatch {
        name: JACKIECHAN_EUROPE,
        game: "Jackie Chan's Action Kung Fu",
        rom_name: "Jackie Chan's Action Kung Fu (Europe)",
        source_crc: 0x7AE5_C002,
        // The USA hack's pack built from the European ROM, PAL: the same code at the same places
        // (`jackiechanwide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "jackiechan-europe-widescreen.zxpk",
        options: JACKIECHAN_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait: LDA $5B / BEQ (the NMI sets $5B).
        idle_loop: Some((0xE090, 0xE093)),
    },
    BuiltinPatch {
        name: JACKIECHAN_JAPAN,
        game: "Jackie Chan's Action Kung Fu",
        rom_name: "Jackie Chan (Japan)",
        source_crc: 0x5928_0BEC,
        // The USA hack built for the Japanese code (`jackiechanwide`, `tools/build.py --pack`:
        // the same code and RAM, bank 11's scroll from $B400 on 21 bytes earlier, the damage 9
        // bytes later, the enemies' making from $F400 on 9 earlier).
        bps: &[],
        pack_file: "jackiechan-japan-widescreen.zxpk",
        options: JACKIECHAN_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait: LDA $5B / BEQ (the NMI sets $5B).
        idle_loop: Some((0xE090, 0xE093)),
    },
    BuiltinPatch {
        name: CONTRA_USA,
        game: "Contra",
        rom_name: "Contra (USA)",
        source_crc: 0xF603_5030,
        // A hack pack (`contrawide`, `tools/build.py --pack`): the code in the zone fantôme, the
        // hooks checked and applied by the core, in two groups (the sprites, the enemies in the
        // margins); "Invincible" and "Smooth scrolling" components of their own. The margins'
        // background up to 248 pixels from the level's screens (`wide_decode/contra.rs`), the
        // enemies 128 pixels past the screen at most.
        bps: &[],
        pack_file: "contra-usa-widescreen.zxpk",
        options: CONTRA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop (the game runs in its NMI): LDA $1A / ADC $34 / STA $34 / JMP.
        idle_loop: Some((0xC057, 0xC05D)),
    },
    BuiltinPatch {
        name: PROBOTECTOR_EUROPE,
        game: "Probotector",
        rom_name: "Probotector (Europe)",
        source_crc: 0xB13F_00D4,
        // The USA hack built for the European code (`contrawide`, `tools/build.py --pack`,
        // -D EUROPE: the same routines and RAM, the code moved), PAL.
        bps: &[],
        pack_file: "probotector-europe-widescreen.zxpk",
        options: CONTRA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // The main loop, at the same place.
        idle_loop: Some((0xC057, 0xC05D)),
    },
    BuiltinPatch {
        name: PROBOTECTOR_EUROPE_NTSC,
        game: "Probotector",
        rom_name: "Probotector (Europe)",
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC, taken by their signatures.
        source_crc: 0xB13F_00D4,
        // The European pack as an NTSC one (`contrawide`, `tools/build.py --pack <out> --ntsc`).
        bps: &[],
        pack_file: "probotector-europe-ntsc-widescreen.zxpk",
        options: CONTRA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC057, 0xC05D)),
    },
    BuiltinPatch {
        name: DUCKTALES2_USA,
        game: "DuckTales 2",
        rom_name: "DuckTales 2 (USA)",
        source_crc: 0x73C7_FCF4,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in three groups (the sprites, the enemies in the margins, the
        // flyers made at the wide edge); the smooth scrolling a component of its own
        // (`ducktales2wide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "ducktales2-usa-widescreen.zxpk",
        options: DUCKTALES2_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: LDA $88 / BNE, until the NMI clears it.
        idle_loop: Some((0xC055, 0xC058)),
    },
    BuiltinPatch {
        name: DUCKTALES2_EUROPE,
        game: "DuckTales 2",
        rom_name: "DuckTales 2 (Europe)",
        source_crc: 0x096D_8364,
        // The USA hack built for this build's code (`ducktales2wide`, `tools/build.py --pack`: its
        // places found by the bytes around them, -D SLOTS10: 10 object slots, their fields 10
        // bytes apart), PAL.
        bps: &[],
        pack_file: "ducktales2-europe-widescreen.zxpk",
        options: DUCKTALES2_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait, at the same place.
        idle_loop: Some((0xC055, 0xC058)),
    },
    BuiltinPatch {
        name: DUCKTALES2_FRANCE,
        game: "DuckTales 2",
        rom_name: "DuckTales 2 (France)",
        source_crc: 0x30C5_E6CF,
        // The USA hack built for this build's code (`ducktales2wide`, `tools/build.py --pack`: its
        // places found by the bytes around them, -D SLOTS10: 10 object slots, their fields 10
        // bytes apart), PAL.
        bps: &[],
        pack_file: "ducktales2-france-widescreen.zxpk",
        options: DUCKTALES2_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait, at the same place.
        idle_loop: Some((0xC055, 0xC058)),
    },
    BuiltinPatch {
        name: DUCKTALES2_GERMANY,
        game: "DuckTales 2",
        rom_name: "DuckTales 2 (Germany)",
        source_crc: 0x0D14_285A,
        // The USA hack built for this build's code (`ducktales2wide`, `tools/build.py --pack`: its
        // places found by the bytes around them, -D SLOTS10: 10 object slots, their fields 10
        // bytes apart), PAL.
        bps: &[],
        pack_file: "ducktales2-germany-widescreen.zxpk",
        options: DUCKTALES2_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait, at the same place.
        idle_loop: Some((0xC055, 0xC058)),
    },
    BuiltinPatch {
        name: DUCKTALES2_JAPAN,
        game: "DuckTales 2",
        rom_name: "DuckTales 2 (Japan)",
        source_crc: 0xEDDC_C468,
        // The USA hack built for this build's code (`ducktales2wide`, `tools/build.py --pack`: its
        // places found by the bytes around them, -D SLOTS10: 10 object slots, their fields 10
        // bytes apart).
        bps: &[],
        pack_file: "ducktales2-japan-widescreen.zxpk",
        options: DUCKTALES2_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait, at the same place.
        idle_loop: Some((0xC055, 0xC058)),
    },
    BuiltinPatch {
        name: BATMAN_USA,
        game: "Batman",
        rom_name: "Batman - The Video Game (USA)",
        source_crc: 0x13C6_617E,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the objects' sprites, the enemy list's window
        // and the enemies asleep in the margins), the aids components of their own; the ROM keeps
        // its size (`batmanwide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "batman-usa-widescreen.zxpk",
        options: BATMAN_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI ($C47C): LDA $F0 / BMI (the NMI clears bit 7).
        idle_loop: Some((0xC482, 0xC485)),
    },
    BuiltinPatch {
        name: BATMAN_EUROPE,
        game: "Batman",
        rom_name: "Batman - The Video Game (Europe)",
        source_crc: 0xD0F7_0E36,
        // The USA hack built from the European ROM, PAL: the same code at the same places (the
        // two differ in bank 15, the NMI and the sound, and a few tables). A European dump whose
        // header says NTSC takes the USA pack by its signatures (`batmanwide`, `tools/build.py
        // --pack`).
        bps: &[],
        pack_file: "batman-europe-widescreen.zxpk",
        options: BATMAN_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI ($C47C), as the USA build's.
        idle_loop: Some((0xC482, 0xC485)),
    },
    BuiltinPatch {
        name: BATMAN_JAPAN,
        game: "Batman",
        rom_name: "Batman (Japan)",
        source_crc: 0x4D78_59A9,
        // The USA hack built for the Japanese code (`batmanwide`, -D JAPAN): Sunsoft's FME-7
        // (mapper 69), the same code and RAM but for the main loop, 4 bytes later.
        bps: &[],
        pack_file: "batman-japan-widescreen.zxpk",
        options: BATMAN_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI ($C47C), as the USA build's.
        idle_loop: Some((0xC482, 0xC485)),
    },
    BuiltinPatch {
        name: FELIX_USA,
        game: "Felix the Cat",
        rom_name: "Felix the Cat (USA)",
        source_crc: 0x2CAA_E01C,
        // A hack pack (`felixthecatwide`, `tools/build.py --pack`): the code in the zone
        // fant?me, the hooks checked and applied by the core (the objects' sprites in the
        // margins, the settings at the NMI's end); "Invincible" and the smooth scrolling
        // components of their own. The margins are the margin decoder's.
        bps: &[],
        pack_file: "felix-usa-widescreen.zxpk",
        options: FELIX_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fant?me.
        zone_data: true,
        // The main loop's wait for the NMI: LDA $29 / BPL (the NMI sets bit 7).
        idle_loop: Some((0xC17B, 0xC17E)),
    },
    BuiltinPatch {
        name: FELIX_EUROPE,
        game: "Felix the Cat",
        rom_name: "Felix the Cat (Europe)",
        source_crc: 0xFBD4_8274,
        // The USA hack built for the European code (`felixthecatwide`, -D EUROPE: the same code
        // and RAM, its fixed bank's code moved by 3 then 11 bytes); a PAL pack.
        bps: &[],
        pack_file: "felix-europe-widescreen.zxpk",
        options: FELIX_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fant?me.
        zone_data: true,
        // The same wait, at the same place.
        idle_loop: Some((0xC17B, 0xC17E)),
    },
    BuiltinPatch {
        name: DUCKTALES_USA,
        game: "DuckTales",
        rom_name: "DuckTales (USA)",
        source_crc: 0xEFB0_9075,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the objects in the margins);
        // "Invincible" and the smooth scrolling components of their own (`ducktaleswide`,
        // `tools/build.py --pack`).
        bps: &[],
        pack_file: "ducktales-usa-widescreen.zxpk",
        options: DUCKTALES_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait for a task the NMI made ready ($FF38-$FF4B).
        idle_loop: Some((0xFF38, 0xFF4D)),
    },
    BuiltinPatch {
        name: DUCKTALES_EUROPE,
        game: "DuckTales",
        rom_name: "DuckTales (Europe)",
        source_crc: 0xD029_F841,
        // The USA hack built for the European code (`ducktaleswide`, `tools/build.py --pack`:
        // the same code, five fixed-bank places 20 bytes earlier), PAL.
        bps: &[],
        pack_file: "ducktales-europe-widescreen.zxpk",
        options: DUCKTALES_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait, at the same place.
        idle_loop: Some((0xFF38, 0xFF4D)),
    },
    BuiltinPatch {
        name: DUCKTALES_EUROPE_NTSC,
        game: "DuckTales",
        rom_name: "DuckTales (Europe)",
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC, taken by their signatures.
        source_crc: 0xD029_F841,
        // The European pack as an NTSC one (`ducktaleswide`, `tools/build.py --pack <out> --ntsc`).
        bps: &[],
        pack_file: "ducktales-europe-ntsc-widescreen.zxpk",
        options: DUCKTALES_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        idle_loop: Some((0xFF38, 0xFF4D)),
    },
    BuiltinPatch {
        name: DUCKTALES_JAPAN,
        game: "DuckTales",
        rom_name: "Wanpaku Duck Yume Bouken (Japan)",
        source_crc: 0xDCB7_C0A1,
        // The USA hack built for the Japanese code (`ducktaleswide`, `tools/build.py --pack`,
        // -D JAPAN: the same engine, its fixed bank's code moved; `JAPAN_PLACES`).
        bps: &[],
        pack_file: "ducktales-japan-widescreen.zxpk",
        options: DUCKTALES_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait, at the same place.
        idle_loop: Some((0xFF38, 0xFF4D)),
    },
    BuiltinPatch {
        name: GHOSTSNGOBLINS_USA,
        game: "Ghosts'n Goblins",
        rom_name: "Ghosts'n Goblins (USA)",
        source_crc: 0xB4E4_879E,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the enemies in the margins);
        // "Invincible" and "Smooth scrolling" components of their own (`ghostsngoblinswide`,
        // `tools/build.py --pack`).
        bps: &[],
        pack_file: "ghostsngoblins-usa-widescreen.zxpk",
        options: GHOSTSNGOBLINS_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's wait for the next round: LDA $4E / CMP $CD / BCC, until the NMI
        // has counted $CD frames (3: the game runs every third frame).
        idle_loop: Some((0xC39C, 0xC3A1)),
    },
    BuiltinPatch {
        name: GHOSTSNGOBLINS_EUROPE,
        game: "Ghosts'n Goblins",
        rom_name: "Ghost'n Goblins (Europe)",
        source_crc: 0x9369_A2F8,
        // The USA hack built for the European code (`ghostsngoblinswide`, `tools/build.py
        // --pack`: its places found by the bytes around them, four of the fixed bank a few
        // bytes further), PAL.
        bps: &[],
        pack_file: "ghostsngoblins-europe-widescreen.zxpk",
        options: GHOSTSNGOBLINS_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The scheduler's wait, ten bytes further.
        idle_loop: Some((0xC3A6, 0xC3AB)),
    },
    BuiltinPatch {
        name: GHOSTSNGOBLINS_EUROPE_NTSC,
        game: "Ghosts'n Goblins",
        rom_name: "Ghost'n Goblins (Europe)",
        // The European build's CRC, its PAL entry above taking it first: this one is for the
        // ROMs of the European code whose header says NTSC, taken by their signatures.
        source_crc: 0x9369_A2F8,
        // The European pack as an NTSC one (`tools/build.py --pack <out> --ntsc`).
        bps: &[],
        pack_file: "ghostsngoblins-europe-ntsc-widescreen.zxpk",
        options: GHOSTSNGOBLINS_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        idle_loop: Some((0xC3A6, 0xC3AB)),
    },
    BuiltinPatch {
        name: MAKAIMURA_JAPAN,
        game: "Makaimura",
        rom_name: "Makaimura (Japan)",
        source_crc: 0xBF36_35CF,
        // The USA hack built for the Japanese code (`ghostsngoblinswide`, `tools/build.py
        // --pack`: its places found by the bytes around them or given, an object's routine and
        // the flyers' table at the Japanese addresses).
        bps: &[],
        pack_file: "makaimura-japan-widescreen.zxpk",
        options: GHOSTSNGOBLINS_OPTIONS,
        after_other_way_state: None,
        advanced: true,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The scheduler's wait, at the USA's place.
        idle_loop: Some((0xC39C, 0xC3A1)),
    },
    BuiltinPatch {
        name: CHIPNDALE_USA,
        game: "Chip 'n Dale Rescue Rangers",
        rom_name: "Chip 'n Dale Rescue Rangers (USA)",
        source_crc: 0x8BF2_9CB6,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites, the enemies in the margins);
        // "Invincible" and "Smooth scrolling" components of their own (`chipndalewide`,
        // `tools/build.py --pack`). Chip to Dale no Daisakusen (Japan) and the Disney Afternoon
        // Collection's ROM (World), the same code, take it by its signatures.
        bps: &[],
        pack_file: "chipndale-usa-widescreen.zxpk",
        options: CHIPNDALE_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's idle pass: no task ready, JMP back to its start.
        idle_loop: Some((0xFEA3, 0xFEA5)),
    },
    BuiltinPatch {
        name: CHIPNDALE_EUROPE,
        game: "Chip 'n Dale Rescue Rangers",
        rom_name: "Chip 'n Dale Rescue Rangers (Europe)",
        source_crc: 0x84F7_FC31,
        // The USA hack built for the European ROM, PAL: the same code at the same places (its
        // banks differ in data only; `chipndalewide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "chipndale-europe-widescreen.zxpk",
        options: CHIPNDALE_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the enemies.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The task scheduler's idle pass: no task ready, JMP back to its start.
        idle_loop: Some((0xFEA3, 0xFEA5)),
    },
    BuiltinPatch {
        name: JOURNEYTOSILIUS_USA,
        game: "Journey to Silius",
        rom_name: "Journey to Silius (USA)",
        source_crc: 0xE2C4_EDCE,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core (the widescreen in one group, the two aids components of their
        // own; `journeytosiliuswide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "journeytosilius-usa-widescreen.zxpk",
        options: JOURNEYTOSILIUS_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: LDA $F9 / BNE, until the NMI clears it.
        idle_loop: Some((0xC8B6, 0xC8B9)),
    },
    BuiltinPatch {
        name: JOURNEYTOSILIUS_EUROPE,
        game: "Journey to Silius",
        rom_name: "Journey to Silius (Europe)",
        source_crc: 0xAB67_1224,
        // The USA hack built for the European code (`journeytosiliuswide`, -D EUROPE: the same
        // RAM and routines, the fixed bank laid out otherwise), PAL.
        bps: &[],
        pack_file: "journeytosilius-europe-widescreen.zxpk",
        options: JOURNEYTOSILIUS_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: LDA $F9 / BNE, until the NMI clears it.
        idle_loop: Some((0xC8CE, 0xC8D1)),
    },
    BuiltinPatch {
        name: RAFWORLD_JAPAN,
        game: "Journey to Silius",
        rom_name: "Raf World (Japan)",
        source_crc: 0x9EFF_96D2,
        // The USA hack built from the Japanese ROM (`journeytosiliuswide`: the USA's code at the
        // USA's places, the title and sprites otherwise).
        bps: &[],
        pack_file: "rafworld-japan-widescreen.zxpk",
        options: JOURNEYTOSILIUS_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: LDA $F9 / BNE, until the NMI clears it.
        idle_loop: Some((0xC8B6, 0xC8B9)),
    },
    BuiltinPatch {
        name: SHATTERHAND_USA,
        game: "Shatterhand",
        rom_name: "Shatterhand (USA)",
        source_crc: 0xAA20_F73D,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core in two groups (the sprites in the margins, the objects kept,
        // asleep and made there); the ROM keeps its size (`shatterhandwide`, `tools/build.py
        // --pack`).
        bps: &[],
        pack_file: "shatterhand-usa-widescreen.zxpk",
        options: SHATTERHAND_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: LDA $0F / CMP #$FF / BEQ (the NMI sets $0F).
        idle_loop: Some((0xFF79, 0xFF7E)),
    },
    BuiltinPatch {
        name: SHATTERHAND_EUROPE,
        game: "Shatterhand",
        rom_name: "Shatterhand (Europe)",
        source_crc: 0x348D_3FF1,
        // The USA hack built for the European (PAL) code (`shatterhandwide`, -D EUROPE: the
        // same code and RAM, its places moved, `tools/build.py` PLACES); a PAL pack.
        bps: &[],
        pack_file: "shatterhand-europe-widescreen.zxpk",
        options: SHATTERHAND_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: LDA $0F / CMP #$FF / BEQ (the NMI sets $0F).
        idle_loop: Some((0xFF90, 0xFF95)),
    },
    BuiltinPatch {
        name: SOLBRAIN_JAPAN,
        game: "Shatterhand",
        rom_name: "Tokkyuu Shirei Solbrain (Japan)",
        source_crc: 0xB701_29F4,
        // The USA hack built for the Japanese code (`shatterhandwide`, -D JAPAN: the same code and
        // RAM, its places moved, `tools/build.py` PLACES).
        bps: &[],
        pack_file: "solbrain-japan-widescreen.zxpk",
        options: SHATTERHAND_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The frame's wait: LDA $0F / CMP #$FF / BEQ (the NMI sets $0F).
        idle_loop: Some((0xFAC0, 0xFAC5)),
    },
    BuiltinPatch {
        name: SHADOW_OF_THE_NINJA_USA,
        game: "Shadow of the Ninja",
        rom_name: "Shadow of the Ninja (USA)",
        source_crc: 0xDDD9_0C39,
        // A hack pack (see `crate::hack_pack`): the code in the zone fantôme, the hooks checked
        // and applied by the core (the sprites, the enemies' zones and the objects' bounds in the
        // margins); the ROM keeps its size (`shadowoftheninjawide`, `tools/build.py --pack`).
        bps: &[],
        pack_file: "shadow-of-the-ninja-usa-widescreen.zxpk",
        options: SHADOW_OF_THE_NINJA_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI: LDA $C8 / CMP #$FF / BEQ (the NMI clears $C8).
        idle_loop: Some((0xE109, 0xE10D)),
    },
    BuiltinPatch {
        name: YAMI_NO_SHIGOTONIN_KAGE_JAPAN,
        game: "Shadow of the Ninja",
        rom_name: "Yami no Shigotonin Kage (Japan)",
        source_crc: 0x9897_7591,
        // The USA hack's pack built for the Japanese code: the same routines, some moved (the
        // frame's dispatch, the enemies' loop, the stages' tables).
        bps: &[],
        pack_file: "yami-no-shigotonin-kage-japan-widescreen.zxpk",
        options: SHADOW_OF_THE_NINJA_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI, two bytes later than the USA's.
        idle_loop: Some((0xE10B, 0xE10F)),
    },
    BuiltinPatch {
        name: BLUE_SHADOW_EUROPE,
        game: "Shadow of the Ninja",
        rom_name: "Blue Shadow (Europe)",
        source_crc: 0xC92B_814B,
        // The USA hack's pack built for the European code, PAL: the same routines, some moved
        // (the enemies' loop, the zones' table, the stages' tables).
        bps: &[],
        pack_file: "blue-shadow-europe-widescreen.zxpk",
        options: SHADOW_OF_THE_NINJA_OPTIONS,
        after_other_way_state: None,
        // The margin decoder alone widens the game; the patch adds the objects.
        advanced: true,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI: LDA $C8 / CMP #$FF / BEQ (the NMI clears $C8).
        idle_loop: Some((0xE109, 0xE10D)),
    },
    BuiltinPatch {
        name: KUNGFU,
        game: "Kung Fu",
        rom_name: "Kung Fu (Japan, USA)",
        source_crc: 0xD5C6_4257,
        // A hack pack (`kungfuwide`, `tools/build.py --pack`): the code in the zone fantôme,
        // the hooks checked and applied by the core (the objects drawn and kept in the margins,
        // the enemies coming in at the wide view's edges); the margins from the nametables (the
        // floors are one pattern in a ring of two nametables: 128 pixels a side).
        bps: &[],
        pack_file: "kungfu-widescreen.zxpk",
        options: KUNGFU_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: JMP $82D3 (the game runs in the NMI).
        idle_loop: Some((0x82D3, 0x82D6)),
    },
    BuiltinPatch {
        name: CITYCONNECTION_USA,
        game: "City Connection",
        rom_name: "City Connection (USA)",
        source_crc: 0xAE86_66B4,
        // A hack pack (`cityconnectionwide`, `tools/build.py --pack`): the code in the zone fantôme,
        // the hooks checked and applied by the core (the frame's settings, the aids); the city of the
        // margins from the ring of two nametables (128 pixels a side), its four highways from the
        // stage the game keeps in RAM (`wide_decode::cityconnection`: the game writes only the
        // screen's cells, the highways running twice as fast as the city). The cars, cats and
        // balloons get a high byte to their x and go on in the margins (margin_enemies).
        bps: &[],
        pack_file: "cityconnection-widescreen.zxpk",
        options: CITYCONNECTION_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI: LDA $63 / AND #$1E... BEQ (the NMI runs the game).
        idle_loop: Some((0xD149, 0xD16E)),
    },
    BuiltinPatch {
        name: GRADIUS_USA,
        game: "Gradius",
        rom_name: "Gradius (USA)",
        source_crc: 0x350D_835E,
        // A hack pack (`gradiuswide`, `tools/build.py --pack`): the code in the zone fantôme,
        // the hooks checked and applied by the core (the frame's settings, the aids). The margins
        // are the margin decoder's (`wide_decode/gradius.rs`: the right one from the nametables, the
        // left one from what the screen showed); 120 pixels a side, the columns the game draws
        // ahead. The margins' enemies are records of the hack (margin_enemies): the stage's list read
        // ahead (asleep until the game makes them), the left margin's, the boss fighters at the edge.
        bps: &[],
        pack_file: "gradius-widescreen.zxpk",
        options: GRADIUS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: JMP $8067 (the game runs in the NMI).
        idle_loop: Some((0x8067, 0x806A)),
    },
    BuiltinPatch {
        name: GRADIUS_EUROPE,
        game: "Gradius",
        rom_name: "Gradius (Europe)",
        source_crc: 0x51C5_1C35,
        // The USA hack built for the European code (`gradiuswide`, `tools/build.py --pack`: the same
        // routines and RAM, the code moved by a few bytes), PAL.
        bps: &[],
        pack_file: "gradius-europe-widescreen.zxpk",
        options: GRADIUS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // The main loop, at the same place.
        idle_loop: Some((0x8067, 0x806A)),
    },
    BuiltinPatch {
        name: GRADIUS_EUROPE_NTSC,
        game: "Gradius",
        rom_name: "Gradius (Europe)",
        source_crc: 0x51C5_1C35,
        // The European build's CRC, its PAL entry above taking it first: this one is for the ROMs
        // of the European code whose header says NTSC, taken by their signatures (`--ntsc`).
        bps: &[],
        pack_file: "gradius-europe-ntsc-widescreen.zxpk",
        options: GRADIUS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // The main loop, at the same place.
        idle_loop: Some((0x8067, 0x806A)),
    },
    BuiltinPatch {
        name: GRADIUS_JAPAN,
        game: "Gradius",
        rom_name: "Gradius (Japan)",
        source_crc: 0xD8EF_F0DF,
        // The USA hack built for the Japanese code (`gradiuswide`, `tools/build.py --pack`: the same
        // routines and RAM, the code moved).
        bps: &[],
        pack_file: "gradius-japan-widescreen.zxpk",
        options: GRADIUS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // The main loop, at the same place.
        idle_loop: Some((0x8067, 0x806A)),
    },
    BuiltinPatch {
        name: LEGEND_OF_KAGE_USA,
        game: "The Legend of Kage",
        rom_name: "Legend of Kage, The (USA)",
        source_crc: 0xBBED_6E6E,
        // A hack pack (`legendofkagewide`, `tools/build.py --pack`): the code in the zone fantôme,
        // the hooks checked and applied by the core (the frame's settings, the aids). The margins
        // are the margin decoder's (`wide_decode/kage.rs`: the forest's horizontal stretches from the
        // map in PRG-ROM, the rest from the nametables). The ninjas get a high byte to their x
        // and live in the margins (margin_enemies, margin_edge_spawns).
        bps: &[],
        pack_file: "legendofkage-widescreen.zxpk",
        options: LEGEND_OF_KAGE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the end of a stretch, the pause, the random numbers ($817A-$818E).
        idle_loop: Some((0x817A, 0x818F)),
    },
    BuiltinPatch {
        name: GOONIES_JAPAN,
        game: "The Goonies",
        rom_name: "Goonies (Japan)",
        source_crc: 0xE6DF_6616,
        // A hack pack (`goonieswide`, `tools/build.py --pack`): the code in the zone fantôme,
        // the hooks checked and applied by the core (the frame's settings, the aids). The margins
        // come from the nametables' ring, limited to the room; the objects past the screen's
        // edges are drawn in them (margin_enemies).
        bps: &[],
        pack_file: "goonies-widescreen.zxpk",
        options: GOONIES_JAPAN_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($8076-$8079).
        idle_loop: Some((0x8076, 0x807A)),
    },
    BuiltinPatch {
        name: CASTLEVANIA2_USA,
        game: "Castlevania II: Simon's Quest",
        rom_name: "Castlevania II - Simon's Quest (USA)",
        source_crc: 0xC471_E42D,
        // A hack pack (`castlevania2wide`, `tools/build.py --pack`): the code in the zone fantôme,
        // the hooks checked and applied by the core (the frame's settings, the area's size kept, the
        // aids). The margins come from the nametables' ring, limited to the area. The objects stay
        // on the original screen.
        bps: &[],
        pack_file: "castlevania2-widescreen.zxpk",
        options: CASTLEVANIA2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($C03C-$C03E).
        idle_loop: Some((0xC03C, 0xC03F)),
    },
    BuiltinPatch {
        name: LEGACY_OF_THE_WIZARD_USA,
        game: "Legacy of the Wizard",
        rom_name: "Legacy of the Wizard (USA)",
        source_crc: 0xF181_C021,
        // A hack pack (`legacyofthewizardwide`, `tools/build.py --pack`): the code in the zone
        // fantôme, the hooks checked and applied by the core (the frame's settings, the aids). The
        // margins are the margin decoder's (`wide_decode/lotw.rs`: the room's map the game keeps in
        // RAM). The room's objects are drawn in the margins (`margin_enemies`).
        bps: &[],
        pack_file: "legacyofthewizard-widescreen.zxpk",
        options: LEGACY_OF_THE_WIZARD_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop's wait for the NMI ($C158-$C15B).
        idle_loop: Some((0xC158, 0xC15C)),
    },
    BuiltinPatch {
        name: CASTLEVANIA3_USA,
        game: "Castlevania III: Dracula's Curse",
        rom_name: "Castlevania III - Dracula's Curse (USA)",
        source_crc: 0xED24_65BE,
        // A hack pack (`cv3wide`, `tools/build.py --pack`): the code in the zone fantôme, the
        // hooks checked and applied by the core (the frame's settings, the aids). The margins are the
        // margin decoder's (`wide_decode/castlevania3.rs`: the room's map the game keeps in RAM); a
        // room that scrolls down shows none.
        bps: &[],
        pack_file: "castlevania3-widescreen.zxpk",
        options: CASTLEVANIA3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the random value stirred while the NMI runs the frame ($E047-$E052).
        idle_loop: Some((0xE047, 0xE053)),
    },
    BuiltinPatch {
        name: CASTLEVANIA3_WORLD,
        game: "Castlevania III: Dracula's Curse",
        rom_name: "Castlevania III - Dracula's Curse (World)",
        source_crc: 0x3095_A71C,
        // The USA pack: this build has the same code where the hack hooks and checks it.
        bps: &[],
        pack_file: "castlevania3-widescreen.zxpk",
        options: CASTLEVANIA3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the random value stirred while the NMI runs the frame ($E047-$E052).
        idle_loop: Some((0xE047, 0xE053)),
    },
    BuiltinPatch {
        name: CASTLEVANIA3_USA_VC,
        game: "Castlevania III: Dracula's Curse",
        rom_name: "Castlevania III - Dracula's Curse (USA) (Virtual Console)",
        source_crc: 0xE701_5A29,
        // The USA pack: this release has the same code where the hack hooks and checks it.
        bps: &[],
        pack_file: "castlevania3-widescreen.zxpk",
        options: CASTLEVANIA3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the random value stirred while the NMI runs the frame ($E047-$E052).
        idle_loop: Some((0xE047, 0xE053)),
    },
    BuiltinPatch {
        name: CASTLEVANIA3_EUROPE,
        game: "Castlevania III: Dracula's Curse",
        rom_name: "Castlevania III - Dracula's Curse (Europe)",
        source_crc: 0x671F_23A8,
        // The USA hack built for the European code (`cv3wide`, `tools/build.py`, -D EUROPE: the
        // fixed bank's code and bank 9's band moved, the rest the USA's); a PAL pack.
        bps: &[],
        pack_file: "castlevania3-europe-widescreen.zxpk",
        options: CASTLEVANIA3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the random value stirred while the NMI runs the frame ($E058-$E063).
        idle_loop: Some((0xE058, 0xE064)),
    },
    BuiltinPatch {
        name: CASTLEVANIA3_EUROPE_VC,
        game: "Castlevania III: Dracula's Curse",
        rom_name: "Castlevania III - Dracula's Curse (Europe) (Virtual Console)",
        source_crc: 0x04C2_DC72,
        // The Europe pack: this release has the same code where the hack hooks and checks it.
        bps: &[],
        pack_file: "castlevania3-europe-widescreen.zxpk",
        options: CASTLEVANIA3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the random value stirred while the NMI runs the frame ($E058-$E063).
        idle_loop: Some((0xE058, 0xE064)),
    },
    BuiltinPatch {
        name: AKUMAJOU_DENSETSU_JAPAN,
        game: "Akumajou Densetsu",
        rom_name: "Akumajou Densetsu (Japan)",
        source_crc: 0xE349_AF38,
        // The USA hack built for the VRC6 build (`cv3wide`, `tools/build.py`, -D JAPAN: the same
        // engine, its code and zero page moved, JAPAN_PLACES).
        bps: &[],
        pack_file: "akumajou-densetsu-widescreen.zxpk",
        options: CASTLEVANIA3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the random value stirred while the NMI runs the frame ($E04B-$E056).
        idle_loop: Some((0xE04B, 0xE057)),
    },
    BuiltinPatch {
        name: ZELDA1_USA,
        game: "The Legend of Zelda",
        rom_name: "Legend of Zelda, The (USA)",
        source_crc: 0x3FE2_72FB,
        // A hack pack (`zelda1wide`, `tools/build.py --pack`): the code in the zone fantôme, the
        // hook checked and applied by the core (the frame's settings, the aids). The margins are the
        // margin decoder's (`wide_decode/zelda1.rs`: the overworld's screens around the one shown,
        // from the game's room data); the dungeons, caves and menus show none.
        bps: &[],
        pack_file: "zelda1-widescreen.zxpk",
        options: ZELDA1_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($E45B-$E45D).
        idle_loop: Some((0xE45B, 0xE45E)),
    },
    BuiltinPatch {
        name: ZELDA1_USA_REV1,
        game: "The Legend of Zelda",
        rom_name: "Legend of Zelda, The (USA) (Rev 1)",
        source_crc: 0xEAF7_ED72,
        // The USA pack: this revision has the same code where the hack hooks and checks it.
        bps: &[],
        pack_file: "zelda1-widescreen.zxpk",
        options: ZELDA1_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($E45B-$E45D).
        idle_loop: Some((0xE45B, 0xE45E)),
    },
    BuiltinPatch {
        name: ZELDA1_USA_COLLECTORS,
        game: "The Legend of Zelda",
        rom_name: "Legend of Zelda, The (USA) (Collector's Edition)",
        source_crc: 0x3454_0318,
        // The USA pack: this edition has the same code where the hack hooks and checks it.
        bps: &[],
        pack_file: "zelda1-widescreen.zxpk",
        options: ZELDA1_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($E45B-$E45D).
        idle_loop: Some((0xE45B, 0xE45E)),
    },
    BuiltinPatch {
        name: ZELDA1_USA_GAMECUBE,
        game: "The Legend of Zelda",
        rom_name: "Legend of Zelda, The (USA) (Rev 1) (GameCube Edition)",
        source_crc: 0x46E0_D37D,
        // The USA pack: this edition has the same code where the hack hooks and checks it.
        bps: &[],
        pack_file: "zelda1-widescreen.zxpk",
        options: ZELDA1_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($E45B-$E45D).
        idle_loop: Some((0xE45B, 0xE45E)),
    },
    BuiltinPatch {
        name: ZELDA1_EUROPE,
        game: "The Legend of Zelda",
        rom_name: "Legend of Zelda, The (Europe)",
        source_crc: 0xED7F_5555,
        // The USA hack built for the European code (`zelda1wide`, `tools/build.py`: the game's
        // sound at another address; a PAL pack).
        bps: &[],
        pack_file: "zelda1-europe-widescreen.zxpk",
        options: ZELDA1_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($E45B-$E45D).
        idle_loop: Some((0xE45B, 0xE45E)),
    },
    BuiltinPatch {
        name: ZELDA1_EUROPE_REV1,
        game: "The Legend of Zelda",
        rom_name: "Legend of Zelda, The (Europe) (Rev 1)",
        source_crc: 0xD44B_412E,
        // The Europe pack: this revision has the same code where the hack hooks and checks it.
        bps: &[],
        pack_file: "zelda1-europe-widescreen.zxpk",
        options: ZELDA1_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($E45B-$E45D).
        idle_loop: Some((0xE45B, 0xE45E)),
    },
    BuiltinPatch {
        name: ZELDA1_JAPAN,
        game: "Zelda no Densetsu 1",
        rom_name: "Zelda no Densetsu 1 - The Hyrule Fantasy (Japan)",
        source_crc: 0x7AE0_BF3C,
        // The USA hack built for the 1994 cartridge (`zelda1wide`, `tools/build.py`): its frame
        // runs in the main loop after the NMI's signal, the same calls at other places.
        bps: &[],
        pack_file: "zelda1-japan-widescreen.zxpk",
        options: ZELDA1_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI's signal ($E463-$E466).
        idle_loop: Some((0xE463, 0xE467)),
    },
    BuiltinPatch {
        name: DRAGON_WARRIOR_USA,
        game: "Dragon Warrior",
        rom_name: "Dragon Warrior (USA)",
        source_crc: 0x3B3F_88F0,
        // A hack pack (`dragonwarriorwide`, `tools/build.py --pack`): the code in the zone fantôme, the
        // hook checked and applied by the core (the frame's margin). The margins are the margin
        // decoder's (`wide_decode/dragonwarrior.rs`: every map's blocks from the game's map data).
        bps: &[],
        pack_file: "dragonwarrior-widescreen.zxpk",
        options: DRAGON_WARRIOR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($FF78-$FF7B).
        idle_loop: Some((0xFF78, 0xFF7C)),
    },
    BuiltinPatch {
        name: DRAGON_WARRIOR_USA_REV1,
        game: "Dragon Warrior",
        rom_name: "Dragon Warrior (USA) (Rev 1)",
        source_crc: 0x2545_214C,
        // The USA pack: this revision has the same code and map data where the hack and the
        // decoder read them.
        bps: &[],
        pack_file: "dragonwarrior-widescreen.zxpk",
        options: DRAGON_WARRIOR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen MMC5: the extension at $3000-$3FFF of the zone fantôme.
        zone_data: true,
        // The main loop: the wait for the NMI ($FF78-$FF7B).
        idle_loop: Some((0xFF78, 0xFF7C)),
    },
    BuiltinPatch {
        name: CRYSTALIS_USA,
        game: "Crystalis",
        rom_name: "Crystalis (USA)",
        source_crc: 0x1335_CB05,
        // A hack pack (`crystaliswide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hook checked and applied by the core (the frame's margin). The margins are the margin
        // decoder's (`wide_decode/crystalis.rs`: every area's screens from the game's map data).
        bps: &[],
        pack_file: "crystalis-widescreen.zxpk",
        options: CRYSTALIS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // The main loop: the wait for the NMI ($C900-$C903).
        idle_loop: Some((0xC900, 0xC904)),
    },
    BuiltinPatch {
        name: CRYSTALIS_USA_EUROPE,
        game: "Crystalis",
        rom_name: "Crystalis (USA, Europe) (SNK 40th Anniversary Collection)",
        source_crc: 0xBBE3_93DB,
        // The USA pack: one byte of this build differs (bank $17), nowhere the hack or the
        // decoder reads.
        bps: &[],
        pack_file: "crystalis-widescreen.zxpk",
        options: CRYSTALIS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // The main loop: the wait for the NMI ($C900-$C903).
        idle_loop: Some((0xC900, 0xC904)),
    },
    BuiltinPatch {
        name: DD2_USA,
        game: "Double Dragon II: The Revenge",
        rom_name: "Double Dragon II - The Revenge (USA)",
        source_crc: 0x13C7_74DD,
        // A hack pack (`dd2wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hook checked and applied by the core (the frame's margin). The margins are the margin
        // decoder's (`wide_decode/dd2.rs`: every mission's screens from the game's screen data).
        bps: &[],
        pack_file: "dd2-widescreen.zxpk",
        options: DD2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // The mission's main loop: the wait for its second NMI ($EDD9-$EDDE).
        idle_loop: Some((0xEDD9, 0xEDDF)),
    },
    BuiltinPatch {
        name: DD2_USA_REV1,
        game: "Double Dragon II: The Revenge",
        rom_name: "Double Dragon II - The Revenge (USA) (Rev 1)",
        source_crc: 0x8A64_0AEF,
        // The USA pack: this revision has the same code where the hack hooks and checks, and
        // the same mission and screen tables the decoder reads.
        bps: &[],
        pack_file: "dd2-widescreen.zxpk",
        options: DD2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // The mission's main loop: the wait for its second NMI ($EDD9-$EDDE).
        idle_loop: Some((0xEDD9, 0xEDDF)),
    },
    BuiltinPatch {
        name: DD2_EUROPE,
        game: "Double Dragon II: The Revenge",
        rom_name: "Double Dragon II - The Revenge (Europe)",
        source_crc: 0xAEB2_D754,
        // A PAL pack of the USA code (`tools/build.py`, its BUILDS): the same places hooked and
        // checked; the decoder the USA one.
        bps: &[],
        pack_file: "dd2-europe-widescreen.zxpk",
        options: DD2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // The mission's main loop: the wait for its second NMI ($EDD9-$EDDE).
        idle_loop: Some((0xEDD9, 0xEDDF)),
    },
    BuiltinPatch {
        name: DD2_JAPAN,
        game: "Double Dragon II: The Revenge",
        rom_name: "Sou Setsu Ryuu II - The Revenge (Japan)",
        source_crc: 0xA665_96D9,
        // Its own pack (`tools/build.py`, its BUILDS): the thrown things' removal at $A433 of
        // bank 5 (the disassembly's place), the rest the USA's; the decoder the USA one.
        bps: &[],
        pack_file: "dd2-japan-widescreen.zxpk",
        options: DD2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // The mission's main loop: the wait for its second NMI ($EDD9-$EDDE).
        idle_loop: Some((0xEDD9, 0xEDDF)),
    },
    BuiltinPatch {
        name: TSB_USA,
        game: "Tecmo Super Bowl",
        rom_name: "Tecmo Super Bowl (USA)",
        source_crc: 0x179A_0D57,
        // A hack pack (`tecmosuperbowlwide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core. The margins are the margin
        // decoder's (`wide_decode/tecmosuperbowl.rs`: the field from the game's field tables).
        bps: &[],
        pack_file: "tsb-widescreen.zxpk",
        options: TSB_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // Not declared: the game's wait, once its tasks are done, is the sprites' sorting loop of
        // bank 23 ($9047-$90CE at $8000), a switched bank's addresses, and the core tells the
        // idle loop by the PC alone (other banks hold other code there). So the overclock is
        // spent whole every frame and no state is ever made at the idle loop.
        idle_loop: None,
    },
    BuiltinPatch {
        name: TSB_JAPAN,
        game: "Tecmo Super Bowl",
        rom_name: "Tecmo Super Bowl (Japan)",
        source_crc: 0x0225_89B9,
        // Its own pack (`tools/build.py`, its BUILDS): the Japanese build has the USA's code and
        // field tables where the hack hooks and the decoder reads.
        bps: &[],
        pack_file: "tsb-japan-widescreen.zxpk",
        options: TSB_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // No idle loop (the USA's).
        idle_loop: None,
    },
    BuiltinPatch {
        name: TSB_USA_BETA,
        game: "Tecmo Super Bowl",
        rom_name: "Tecmo Super Bowl (USA) (Beta)",
        source_crc: 0xDB2D_4F9D,
        // Its own pack (`tools/build.py`, its BUILDS, `-D BETA`): the prototype has the release's
        // code moved (fixed bank -4 to -68, bank 20 -13, bank 23 -139, the clock task -4) and its
        // zero page one byte lower from $72; its field tables 5 bytes earlier (`wide_decode`).
        bps: &[],
        pack_file: "tsb-beta-widescreen.zxpk",
        options: TSB_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // No idle loop (the USA's).
        idle_loop: None,
    },
    BuiltinPatch {
        name: NG_USA,
        game: "Ninja Gaiden",
        rom_name: "Ninja Gaiden (USA)",
        source_crc: 0x7C4A_72D8,
        // A hack pack (`ninjagaidenwide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core. The margins are the margin
        // decoder's (`wide_decode/ninjagaiden.rs`: every room from the game's layouts).
        bps: &[],
        pack_file: "ng-widescreen.zxpk",
        options: NG_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        // The pack's code runs in the execution zone, open from power-on.
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // The extension at $3000-$3FFF of the zone fantome.
        zone_data: true,
        // wait_nmi: BIT $1F / BPL ($F104-$F107).
        idle_loop: Some((0xF104, 0xF108)),
    },
    BuiltinPatch {
        name: NG_USA_BETA,
        game: "Ninja Gaiden",
        rom_name: "Ninja Gaiden (USA) (Beta)",
        source_crc: 0x6EEA_1B10,
        // Its own pack (`ninjagaidenwide/tools/build.py`, its BUILDS): the USA's code at the same places; the
        // decoder the USA one.
        bps: &[],
        pack_file: "ng-beta-widescreen.zxpk",
        options: NG_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // wait_nmi.
        idle_loop: Some((0xF104, 0xF108)),
    },
    BuiltinPatch {
        name: NG_EUROPE_VC,
        game: "Ninja Gaiden",
        rom_name: "Shadow Warriors - Ninja Gaiden (Europe) (Virtual Console)",
        source_crc: 0x2FE4_B645,
        // Its own pack (`ninjagaidenwide/tools/build.py`, its BUILDS): the USA's code at the same places (NTSC); the
        // decoder the USA one.
        bps: &[],
        pack_file: "ng-europe-vc-widescreen.zxpk",
        options: NG_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // wait_nmi.
        idle_loop: Some((0xF104, 0xF108)),
    },
    BuiltinPatch {
        name: NG_JAPAN,
        game: "Ninja Gaiden",
        rom_name: "Ninja Ryuuken Den (Japan)",
        source_crc: 0xD7CB_398F,
        // Its own pack (`ninjagaidenwide/tools/build.py`, its BUILDS): its code moved: read_joy $E806, wait_nmi $F0F1, hurt_ryu $E1A3, the exit $E88D; the
        // decoder the USA one.
        bps: &[],
        pack_file: "ng-japan-widescreen.zxpk",
        options: NG_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // wait_nmi.
        idle_loop: Some((0xF0F1, 0xF0F5)),
    },
    BuiltinPatch {
        name: NG_JAPAN_WII,
        game: "Ninja Gaiden",
        rom_name: "Ninja Ryuuken Den (Japan) (Wii Virtual Console)",
        source_crc: 0x00EB_EB79,
        // Its own pack (`ninjagaidenwide/tools/build.py`, its BUILDS): the Japanese build's code; the
        // decoder the USA one.
        bps: &[],
        pack_file: "ng-japan-wii-widescreen.zxpk",
        options: NG_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // wait_nmi.
        idle_loop: Some((0xF0F1, 0xF0F5)),
    },
    BuiltinPatch {
        name: NG_JAPAN_WIIU,
        game: "Ninja Gaiden",
        rom_name: "Ninja Gaiden (Japan) (Wii U Virtual Console)",
        source_crc: 0x7FBF_D559,
        // Its own pack (`ninjagaidenwide/tools/build.py`, its BUILDS): the Japanese build's code; the
        // decoder the USA one.
        bps: &[],
        pack_file: "ng-japan-wiiu-widescreen.zxpk",
        options: NG_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // wait_nmi.
        idle_loop: Some((0xF0F1, 0xF0F5)),
    },
    BuiltinPatch {
        name: NG_EUROPE,
        game: "Ninja Gaiden",
        rom_name: "Shadow Warriors - Ninja Gaiden (Europe)",
        source_crc: 0x709C_9399,
        // Its own pack (`ninjagaidenwide/tools/build.py`, its BUILDS): PAL, its code moved: the NMI $ECB5, read_joy $E8A1, wait_nmi $F1A0, hurt_ryu $E1A9, the exit $E928; the
        // decoder the USA one.
        bps: &[],
        pack_file: "ng-europe-widescreen.zxpk",
        options: NG_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // wait_nmi.
        idle_loop: Some((0xF1A0, 0xF1A4)),
    },
    BuiltinPatch {
        name: BC_USA,
        game: "Bionic Commando",
        rom_name: "Bionic Commando (USA)",
        source_crc: 0xD257_4720,
        // A hack pack (`bioniccommandowide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/bioniccommando.rs`: every area from the game's screen layouts). The main
        // loop's wait for the NMI ($C123-$C128).
        bps: &[],
        pack_file: "bc-widescreen.zxpk",
        options: BC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC123, 0xC128)),
    },
    BuiltinPatch {
        name: BC_EUROPE,
        game: "Bionic Commando",
        rom_name: "Bionic Commando (Europe)",
        source_crc: 0xFA7E_E642,
        // Its own pack (PAL) of the USA's code, at the USA's places but two in its fixed bank's
        // $E1E3-$E9DF, moved $30 bytes down ($E80E to $E7DE, $E7D7 to $E7A7); the decoder the
        // USA one.
        bps: &[],
        pack_file: "bc-europe-widescreen.zxpk",
        options: BC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC123, 0xC128)),
    },
    BuiltinPatch {
        name: BC_JAPAN,
        game: "Bionic Commando",
        rom_name: "Hitler no Fukkatsu - Top Secret (Japan)",
        source_crc: 0x16A0_A3A3,
        // The Japanese original, another program (38 object slots in PRG-RAM): its own pack, the
        // same code assembled for its RAM and hooked at its own places (`tools/build.py`,
        // `JAPAN_HOOKS`); the decoder reads its screens, layouts and blocks from PRG-RAM, where
        // its area's set-up copies them. The main loop's wait for the NMI ($C106-$C10B).
        bps: &[],
        pack_file: "bc-japan-widescreen.zxpk",
        options: BC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC106, 0xC10B)),
    },
    BuiltinPatch {
        name: TMNT2_USA,
        game: "Teenage Mutant Ninja Turtles II - The Arcade Game",
        rom_name: "Teenage Mutant Ninja Turtles II - The Arcade Game (USA)",
        source_crc: 0xA921_7EA2,
        // A hack pack (`tmnt2wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/tmnt2.rs`: every stage from the game's screen layouts). The game runs
        // whole in its NMI; its main loop only stirs the random number $22 ($FDE7-$FDF2): the
        // idle loop, where the overclock ends (it then serves only an NMI still running there).
        bps: &[],
        pack_file: "tmnt2-widescreen.zxpk",
        options: TMNT2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFDE7, 0xFDF2)),
    },
    BuiltinPatch {
        name: TMNT2_EUROPE,
        game: "Teenage Mutant Ninja Turtles II - The Arcade Game",
        rom_name: "Teenage Mutant Hero Turtles II - The Arcade Game (Europe)",
        source_crc: 0xC565_7C12,
        // Its own pack (PAL) of the USA's code: the switchable banks' at the same places, the fixed
        // banks' 4 to 7 bytes on (`tmnt2wide`, `tools/build.py`); the decoder's tables 7 bytes on
        // (`wide_decode::tmnt2::EUROPE`).
        bps: &[],
        pack_file: "tmnt2-europe-widescreen.zxpk",
        options: TMNT2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFDEE, 0xFDF9)),
    },
    BuiltinPatch {
        name: TMNT2_AUSTRALIA,
        game: "Teenage Mutant Ninja Turtles II - The Arcade Game",
        rom_name: "Teenage Mutant Ninja Turtles II - The Arcade Game (Australia)",
        source_crc: 0x7BCC_AFBB,
        // The European code but for its text: the European places and decoder tables
        // (`wide_decode::tmnt2::EUROPE`), a pack of its own (PAL).
        bps: &[],
        pack_file: "tmnt2-australia-widescreen.zxpk",
        options: TMNT2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFDEE, 0xFDF9)),
    },
    BuiltinPatch {
        name: TMNT2_JAPAN,
        game: "Teenage Mutant Ninja Turtles II - The Arcade Game",
        rom_name: "Teenage Mutant Ninja Turtles (Japan)",
        source_crc: 0x4A60_1A2C,
        // The Japanese original (VRC4): the USA hack built for its moved code, its bank pair
        // mapping and its players' sprite tables (`tmnt2wide`, `tools/build.py`); the decoder's
        // tables at their own places (`wide_decode::tmnt2::JAPAN`).
        bps: &[],
        pack_file: "tmnt2-japan-widescreen.zxpk",
        options: TMNT2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFE0D, 0xFE18)),
    },
    BuiltinPatch {
        name: KI_USA,
        game: "Kid Icarus",
        rom_name: "Kid Icarus (USA, Europe)",
        source_crc: 0xD9F0_749F,
        // A hack pack (`kidicaruswide`, `tools/build.py --pack`): the code in the zone fantome
        // (8 KiB at $2000, its RAM at $5000, no zone data), the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/kidicarus.rs`: the vertical stages' margins black, the horizontal stages'
        // screens, the fortresses' rooms left and right). The game runs in its NMI; between two
        // NMIs each stage loop calls the stirring of the random number ($EB21-$EB2D): the idle
        // loop, so that the overclock does not stir it more.
        bps: &[],
        pack_file: "ki-widescreen.zxpk",
        options: KI_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xEB21, 0xEB2D)),
    },
    BuiltinPatch {
        name: KI_REV1,
        game: "Kid Icarus",
        rom_name: "Kid Icarus (USA, Europe) (Rev 1)",
        source_crc: 0xD67F_D6A6,
        // The Kid Icarus pack built for this build (`kidicaruswide`, its places moved by $38 in the
        // fixed bank from the damage on), the same margins and options; the stirring at $EB59.
        bps: &[],
        pack_file: "ki-rev1-widescreen.zxpk",
        options: KI_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xEB59, 0xEB65)),
    },
    BuiltinPatch {
        name: KI_REV1_VC,
        game: "Kid Icarus",
        rom_name: "Kid Icarus (USA, Europe) (Rev 1) (Virtual Console)",
        source_crc: 0x654E_C7C0,
        // The Kid Icarus pack built for this build (`kidicaruswide`, its places moved by $38 in the
        // fixed bank from the damage on), the same margins and options; the stirring at $EB59.
        bps: &[],
        pack_file: "ki-rev1-vc-widescreen.zxpk",
        options: KI_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xEB59, 0xEB65)),
    },
    BuiltinPatch {
        name: STARTROPICS_USA,
        game: "StarTropics",
        rom_name: "StarTropics (USA)",
        source_crc: 0x8891_29CB,
        // A hack pack (`startropicswide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/startropics.rs`: the overworld's screens around, the dungeons' rooms beside).
        // The game's logic runs in its NMI; the main loop waits on a frame counter the NMI counts
        // down (WaitFrame, bank 31 $E5BC).
        bps: &[],
        pack_file: "startropics-widescreen.zxpk",
        options: STARTROPICS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE5BC, 0xE5BF)),
    },
    BuiltinPatch {
        name: STARTROPICS_USA_VC,
        game: "StarTropics",
        rom_name: "StarTropics (USA) (Virtual Console)",
        source_crc: 0xE7B3_4C02,
        // The USA pack: this release has the same code where the hack hooks and checks it (only 29
        // bytes of banks 3 and 5 differ).
        bps: &[],
        pack_file: "startropics-widescreen.zxpk",
        options: STARTROPICS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE5BC, 0xE5BF)),
    },
    BuiltinPatch {
        name: STARTROPICS_EUROPE,
        game: "StarTropics",
        rom_name: "StarTropics (Europe)",
        source_crc: 0x9984_22FC,
        // The USA hack built for the European code (`startropicswide`, `tools/build.py`, -D EUROPE:
        // bank 30's NMI and ReadControllers moved, banks 25, 26, 28 and 29 the USA's); a PAL pack.
        // The decoder's RoomDrawOpData is 9 bytes later. WaitFrame is at the USA's place.
        bps: &[],
        pack_file: "startropics-europe-widescreen.zxpk",
        options: STARTROPICS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE5BC, 0xE5BF)),
    },
    BuiltinPatch {
        name: STARTROPICS_EUROPE_VC,
        game: "StarTropics",
        rom_name: "StarTropics (Europe) (Virtual Console)",
        source_crc: 0xF6A6_4735,
        // The European pack: this release has the same code where the hack hooks and checks it
        // (only 29 bytes of banks 3 and 5 differ, as in the USA one).
        bps: &[],
        pack_file: "startropics-europe-widescreen.zxpk",
        options: STARTROPICS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE5BC, 0xE5BF)),
    },
    BuiltinPatch {
        name: LF_USA,
        game: "Life Force - Salamander",
        rom_name: "Life Force (USA)",
        source_crc: 0xC4BC_85A2,
        // A hack pack (`lifeforcewide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/lifeforce.rs`: the horizontal stages). The idle loop is the main loop
        // ($E761-$E76A), which only stirs the random number $2D between two NMIs: the overclock
        // ends there, so a frame that does not need it adds no turn of the stirring.
        bps: &[],
        pack_file: "lf-widescreen.zxpk",
        options: LF_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE761, 0xE76A)),
    },
    BuiltinPatch {
        name: LF_REV1,
        game: "Life Force - Salamander",
        rom_name: "Life Force (USA) (Rev 1)",
        source_crc: 0x4061_D767,
        // The Life Force pack built for this build (`lifeforcewide`, `-D REV1`: the sprite build one
        // byte later, the pause's frame at $FDB2, the NMI's last call to $F54B; the engine at the
        // USA build's places), the same margins and options.
        bps: &[],
        pack_file: "lf-widescreen-rev1.zxpk",
        options: LF_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE761, 0xE76A)),
    },
    BuiltinPatch {
        name: LF_EUROPE_VC,
        game: "Life Force - Salamander",
        rom_name: "Life Force - Salamander (Europe) (Virtual Console)",
        source_crc: 0xD1DF_88C6,
        // The Rev 1 layout (`-D REV1`) in a PAL pack, the same margins and options.
        bps: &[],
        pack_file: "lf-widescreen-europe-vc.zxpk",
        options: LF_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE761, 0xE76A)),
    },
    BuiltinPatch {
        name: LF_EUROPE,
        game: "Life Force - Salamander",
        rom_name: "Life Force - Salamander (Europe)",
        source_crc: 0x7002_FE8D,
        // The Life Force pack built for this build (`-D EUROPE`, PAL: the sprite build $11 bytes
        // earlier, the pause's frame at $FDA0, the NMI's last call to $F539; the engine at the USA
        // build's places), the same margins and options.
        bps: &[],
        pack_file: "lf-widescreen-europe.zxpk",
        options: LF_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE761, 0xE76A)),
    },
    BuiltinPatch {
        name: SAL_JAPAN,
        game: "Life Force - Salamander",
        rom_name: "Salamander (Japan)",
        source_crc: 0xAC65_2B47,
        // The Life Force pack built for the Japanese game (`lifeforcewide`, `-D SALAMANDER`): VRC3,
        // the engine moved and partly reworked (the sprite build rewritten in bank 3, the pages
        // packed, the blocks' tiles in PRG-RAM, terrain types), each place found by its role; the
        // margins the decoder's (`wide_decode/lifeforce.rs`, `SALAMANDER`), the same options. The
        // idle loop is its main loop ($E66E-$E677).
        bps: &[],
        pack_file: "sal-widescreen.zxpk",
        options: LF_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE66E, 0xE677)),
    },
    BuiltinPatch {
        name: ICEHOCKEY_USA,
        game: "Ice Hockey",
        rom_name: "Ice Hockey (USA)",
        source_crc: 0xAE64_CA77,
        // A hack pack (`icehockeywide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/icehockey.rs`: the rink the game draws whole). The main loop's wait
        // ($8050-$8058: it clears $07 and jumps to itself).
        bps: &[],
        pack_file: "icehockey-widescreen.zxpk",
        options: ICEHOCKEY_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x8050, 0x8059)),
    },
    BuiltinPatch {
        name: MANIACMANSION_USA,
        game: "Maniac Mansion",
        rom_name: "Maniac Mansion (USA)",
        source_crc: 0x0D9F_5BD1,
        // A hack pack (`maniacmansionwide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core, all in the options' components (the
        // core none: every option off, the original cycle for cycle). The margins are the margin
        // decoder's (`wide_decode/maniacmansion.rs`: the room the game keeps whole in its two
        // nametables, black past its ends). The main loop's wait for its next tick ($C126-$C12C: LDA $B8 /
        // CMP $6119 / BCC).
        bps: &[],
        pack_file: "maniacmansion-widescreen.zxpk",
        options: MANIACMANSION_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC126, 0xC12D)),
    },
    BuiltinPatch {
        name: MANIACMANSION_USA_BETA,
        game: "Maniac Mansion",
        rom_name: "Maniac Mansion (USA) (Beta)",
        source_crc: 0xDE0C_29A9,
        // The pack of Maniac Mansion (USA): its hooks find their bytes in the beta too (its code
        // is the USA's at every place; its scripts and texts differ).
        bps: &[],
        pack_file: "maniacmansion-widescreen.zxpk",
        options: MANIACMANSION_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC126, 0xC12D)),
    },
    maniacmansion_europe(MANIACMANSION_EUROPE, "Maniac Mansion (Europe)", 0xF59C_FC3D, "maniacmansion-europe-widescreen.zxpk"),
    maniacmansion_europe(MANIACMANSION_FRANCE, "Maniac Mansion (France)", 0xF4B7_0BFE, "maniacmansion-france-widescreen.zxpk"),
    maniacmansion_europe(MANIACMANSION_GERMANY, "Maniac Mansion (Germany)", 0x60EA_98A0, "maniacmansion-germany-widescreen.zxpk"),
    maniacmansion_europe(MANIACMANSION_ITALY, "Maniac Mansion (Italy)", 0xDC52_9482, "maniacmansion-italy-widescreen.zxpk"),
    maniacmansion_europe(MANIACMANSION_SPAIN, "Maniac Mansion (Spain)", 0xF5B2_AFCA, "maniacmansion-spain-widescreen.zxpk"),
    maniacmansion_europe(MANIACMANSION_SWEDEN, "Maniac Mansion (Sweden)", 0x3F2B_DA65, "maniacmansion-sweden-widescreen.zxpk"),
    BuiltinPatch {
        name: TMNT3_USA,
        game: "Teenage Mutant Ninja Turtles III - The Manhattan Project",
        rom_name: "Teenage Mutant Ninja Turtles III - The Manhattan Project (USA)",
        source_crc: 0xBB6D_7949,
        // A hack pack (`tmnt3wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/tmnt3.rs`: the stage's screens from the game's layouts). The game runs in
        // its NMI; the main loop stirs the random number $43/$44 between NMIs ($F7F1-$F813): the
        // game's wait, where Zaxnes ends the overclock.
        bps: &[],
        pack_file: "tmnt3-widescreen.zxpk",
        options: TMNT3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF7F1, 0xF813)),
    },
    BuiltinPatch {
        name: TMNT3_JAPAN,
        game: "Teenage Mutant Ninja Turtles III - The Manhattan Project",
        rom_name: "Teenage Mutant Ninja Turtles 2 - The Manhattan Project (Japan)",
        source_crc: 0x490E_8A4C,
        // Its own pack (`tmnt3wide`, `tools/build.py`, its BUILDS): the Japanese build (Konami
        // VRC4) keeps the USA's banks 0-29 and RAM; its fixed banks are its own (the sprite
        // build 115 bytes earlier, the NMI's calls at $F92C and $F95D, the reset at $F88B). The
        // margins are the USA's decoder. The main loop's wait moved with bank 31 ($F8D6-$F8F8).
        bps: &[],
        pack_file: "tmnt3-japan-widescreen.zxpk",
        options: TMNT3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF8D6, 0xF8F8)),
    },
    BuiltinPatch {
        name: BLADESOFSTEEL_USA,
        game: "Blades of Steel",
        rom_name: "Blades of Steel (USA)",
        source_crc: 0x8AB5_2A24,
        // A hack pack (`bladesofsteelwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/bladesofsteel.rs`: the rink from the game's map in bank 1). The game runs
        // in its NMI; the main loop at $C1FB only stirs the random number $24 until the next one:
        // the overclock ends there, so an NMI on time gets no extra turns of it.
        bps: &[],
        pack_file: "bladesofsteel-widescreen.zxpk",
        options: BLADESOFSTEEL_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC1FB, 0xC203)),
    },
    BuiltinPatch {
        name: BLADESOFSTEEL_USA_VC,
        game: "Blades of Steel",
        rom_name: "Blades of Steel (USA) (Virtual Console)",
        source_crc: 0x1394_B713,
        // The USA pack: this release has the same code where the hack hooks and checks it (5
        // bytes of the fixed bank differ, $ED12-$ED2A); the margin decoder of the USA.
        bps: &[],
        pack_file: "bladesofsteel-widescreen.zxpk",
        options: BLADESOFSTEEL_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC1FB, 0xC203)),
    },
    BuiltinPatch {
        name: BLADESOFSTEEL_EUROPE,
        game: "Blades of Steel",
        rom_name: "Blades of Steel (Europe)",
        source_crc: 0xC0ED_EDD0,
        // The USA hack built for the European ROM (`bladesofsteelwide`, `tools/build.py`): every
        // hook and check at the USA's place; a PAL pack. The decoder reads bank 1's map tables,
        // moved in this build, from the code's operands.
        bps: &[],
        pack_file: "bladesofsteel-europe-widescreen.zxpk",
        options: BLADESOFSTEEL_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC1FB, 0xC203)),
    },
    BuiltinPatch {
        name: BLADESOFSTEEL_EUROPE_VC,
        game: "Blades of Steel",
        rom_name: "Blades of Steel (Europe) (Virtual Console)",
        source_crc: 0x8110_29EE,
        // The Europe pack: this release has the same code where the hack hooks and checks it.
        bps: &[],
        pack_file: "bladesofsteel-europe-widescreen.zxpk",
        options: BLADESOFSTEEL_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC1FB, 0xC203)),
    },
    BuiltinPatch {
        name: SUPERDODGEBALL_USA,
        game: "Super Dodge Ball",
        rom_name: "Super Dodge Ball (USA)",
        source_crc: 0x6899_71F9,
        // A hack pack (`superdodgeballwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/superdodgeball.rs`: the court the game draws whole). The players in the
        // margins: the game's off-screen freeze and the sprite build's clips widened. The main
        // loop runs a phase of its frame per NMI and waits for the NMI to clear `$0106`
        // (`$F1A2`): the idle loop.
        bps: &[],
        pack_file: "superdodgeball-widescreen.zxpk",
        options: SUPERDODGEBALL_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF1A2, 0xF1A6)),
    },
    BuiltinPatch {
        name: SUPERDODGEBALL_USA_VC,
        game: "Super Dodge Ball",
        rom_name: "Super Dodge Ball (USA) (Virtual Console)",
        source_crc: 0xBEBB_4E01,
        // The USA pack: nine bytes of this build differ (the fixed bank's flashes, $F81C-$F84A),
        // nowhere the hack or the decoder reads.
        bps: &[],
        pack_file: "superdodgeball-widescreen.zxpk",
        options: SUPERDODGEBALL_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF1A2, 0xF1A6)),
    },
    BuiltinPatch {
        name: SUPERDODGEBALL_JAPAN,
        game: "Super Dodge Ball",
        rom_name: "Nekketsu Koukou Dodgeball-bu (Japan)",
        source_crc: 0x62C6_7984,
        // The Japanese original's pack (`superdodgeballwide`, `-D JAPAN`): the same code, the
        // fixed bank's routines from $E32D on $6D further, the pause's test $18 further, the
        // damage $1A nearer, its own copy of the sprite build; the same margins and options.
        bps: &[],
        pack_file: "superdodgeball-japan-widescreen.zxpk",
        options: SUPERDODGEBALL_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF1A2, 0xF1A6)),
    },
    BuiltinPatch {
        name: SUPERDODGEBALL_JAPAN_VC,
        game: "Super Dodge Ball",
        rom_name: "Nekketsu Koukou Dodgeball-bu (Japan) (Virtual Console)",
        source_crc: 0xAED3_8D5A,
        // The Japanese pack: this build's flashes differ ($F834 on), nowhere the hack or the
        // decoder reads.
        bps: &[],
        pack_file: "superdodgeball-japan-widescreen.zxpk",
        options: SUPERDODGEBALL_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF1A2, 0xF1A6)),
    },
    BuiltinPatch {
        name: ADVENTUREISLAND2_USA,
        game: "Adventure Island II",
        rom_name: "Adventure Island II (USA)",
        source_crc: 0x771C_8855,
        // A hack pack (`adventureisland2wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/adventureisland2.rs`: the round's screens from the game's layouts). The game's
        // logic runs in its NMI; the main loop waits for it at $E0B5 (LDA $26 / BEQ) and runs the
        // script engine once a frame: the overclock ends at that wait.
        bps: &[],
        pack_file: "adventureisland2-widescreen.zxpk",
        options: ADVENTUREISLAND2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE0B5, 0xE0B8)),
    },
    BuiltinPatch {
        name: GIJOE_USA,
        game: "G.I. Joe - A Real American Hero",
        rom_name: "G.I. Joe - A Real American Hero (USA)",
        source_crc: 0x1D2D_93FF,
        // A hack pack (`gijoewide`, `tools/build.py --pack`): the code in the zone fantome, the hooks
        // checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/gijoe.rs`: the area's map). The play loop waits for the NMI at $C205
        // (INC $B8 / LDA $6D / BMI): the overclock ends at that wait.
        bps: &[],
        pack_file: "gijoe-widescreen.zxpk",
        options: GIJOE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC205, 0xC20B)),
    },
    BuiltinPatch {
        name: DRAGONWARRIOR2_USA,
        game: "Dragon Warrior II",
        rom_name: "Dragon Warrior II (USA)",
        source_crc: 0x8C5A_784E,
        // A hack pack (`dragonwarrior2wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/dragonwarrior2.rs`: the town or dungeon decoded in PRG-RAM at $7800, the
        // overworld's runs in bank 3). The main loop waits for the NMI at $C1E5 (LDA $00 / BNE):
        // the overclock ends at that wait.
        bps: &[],
        pack_file: "dragonwarrior2-widescreen.zxpk",
        options: DRAGONWARRIOR2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC1E5, 0xC1E8)),
    },
    BuiltinPatch {
        name: DRAGONQUEST2_JAPAN,
        game: "Dragon Warrior II",
        rom_name: "Dragon Quest II - Akuryou no Kamigami (Japan)",
        source_crc: 0x4834_9B0B,
        // The Japanese build's own pack (`dragonwarrior2wide`, `tools/build.py`, `-D JAPAN`: UNROM,
        // the same engine moved; the people's frame settings at the NMI's release of the wait,
        // no_slowdown in the sound's IRQ), the same options. The decoder's Japanese layout: the
        // towns and dungeons read from bank 2 with their roof runs, no PRG-RAM. The main loop
        // waits for the NMI at $C0E7 (LDA $00 / BNE).
        bps: &[],
        pack_file: "dragonquest2-japan-widescreen.zxpk",
        options: DRAGONWARRIOR2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC0E7, 0xC0EA)),
    },
    BuiltinPatch {
        name: RIVERCITYRANSOM_USA,
        game: "River City Ransom",
        rom_name: "River City Ransom (USA)",
        source_crc: 0xE9C3_87EC,
        // A hack pack (`rivercityransomwide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/rivercityransom.rs`: the section's screens from the game's records). The
        // play loop runs on a 30 Hz beat and waits for it at $F2C9 (LDA $010B / CMP #$02 / BCC):
        // the overclock ends at that wait.
        bps: &[],
        pack_file: "rcr-widescreen.zxpk",
        options: RIVERCITYRANSOM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF2C9, 0xF2CF)),
    },
    BuiltinPatch {
        name: STREETGANGS_EUROPE,
        game: "River City Ransom",
        rom_name: "Street Gangs (Europe)",
        source_crc: 0xF5A1_B8FB,
        // The USA build's pack in PAL (`BUILDS` of `rivercityransomwide/tools/build.py`): the same code
        // and tables at every place the hack uses, the text translated.
        bps: &[],
        pack_file: "rcr-europe-widescreen.zxpk",
        options: RIVERCITYRANSOM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF2C9, 0xF2CF)),
    },
    BuiltinPatch {
        name: STREETGANGS_EUROPE_VC,
        game: "River City Ransom",
        rom_name: "Street Gangs (Europe) (Virtual Console)",
        source_crc: 0x3CEE_FAD6,
        // The Virtual Console dump of the European build: the same pack.
        bps: &[],
        pack_file: "rcr-europe-widescreen.zxpk",
        options: RIVERCITYRANSOM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF2C9, 0xF2CF)),
    },
    BuiltinPatch {
        name: DOWNTOWN_NEKKETSU_JAPAN,
        game: "River City Ransom",
        rom_name: "Downtown - Nekketsu Monogatari (Japan)",
        source_crc: 0x2A3C_A509,
        // The Japanese original's own pack (`-D JAPAN`): the sprite tests, the scroll call and the
        // Select test moved in the fixed bank, the calls the hooks replace to moved routines.
        bps: &[],
        pack_file: "rcr-japan-widescreen.zxpk",
        options: RIVERCITYRANSOM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF2C9, 0xF2CF)),
    },
    BuiltinPatch {
        name: DOWNTOWN_NEKKETSU_JAPAN_VC,
        game: "River City Ransom",
        rom_name: "Downtown - Nekketsu Monogatari (Japan) (Virtual Console)",
        source_crc: 0x39A1_8397,
        // The Virtual Console dump of the Japanese build (bank 5 and the CHR differ): the same pack.
        bps: &[],
        pack_file: "rcr-japan-widescreen.zxpk",
        options: RIVERCITYRANSOM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF2C9, 0xF2CF)),
    },
    BuiltinPatch {
        name: WILLOW_USA,
        game: "Willow",
        rom_name: "Willow (USA)",
        source_crc: 0x103E_7E7F,
        // A hack pack (`willowwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/willow.rs`: the screens left and right of the one in play, from the game's
        // map data). The main loop waits for the NMI at $C131 (LDA $22 / BNE): the overclock ends
        // at that wait.
        bps: &[],
        pack_file: "willow-widescreen.zxpk",
        options: WILLOW_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC131, 0xC134)),
    },
    BuiltinPatch {
        name: WILLOW_EUROPE,
        game: "Willow",
        rom_name: "Willow (Europe)",
        source_crc: 0xD932_3EE6,
        // The USA pack's code at the same places, built for PAL.
        // A hack pack (`willowwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/willow.rs`: the screens left and right of the one in play, from the game's
        // map data). The main loop waits for the NMI at $C131 (LDA $22 / BNE): the overclock ends
        // at that wait.
        bps: &[],
        pack_file: "willow-europe-widescreen.zxpk",
        options: WILLOW_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC131, 0xC134)),
    },
    BuiltinPatch {
        name: WILLOW_JAPAN,
        game: "Willow",
        rom_name: "Willow (Japan)",
        source_crc: 0x7527_43EC,
        // The USA pack's code, its fixed bank shifted (the continue's tail at $DF4D).
        // A hack pack (`willowwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/willow.rs`: the screens left and right of the one in play, from the game's
        // map data). The main loop waits for the NMI at $C131 (LDA $22 / BNE): the overclock ends
        // at that wait.
        bps: &[],
        pack_file: "willow-japan-widescreen.zxpk",
        options: WILLOW_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC131, 0xC134)),
    },
    BuiltinPatch {
        name: NINJAGAIDEN2_USA,
        game: "Ninja Gaiden II",
        rom_name: "Ninja Gaiden II - The Dark Sword of Chaos (USA)",
        source_crc: 0xB780_521C,
        // A hack pack (`ninjagaiden2wide`, `tools/build.py --pack`): the code in the zone fantome,
        // the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/ninjagaiden2.rs`: the areas' layouts in PRG-ROM). The play loop waits for
        // the NMI at $9BD9 (bank 4: BIT $15 / BPL): the overclock ends at that wait.
        bps: &[],
        pack_file: "ninjagaiden2-widescreen.zxpk",
        options: NINJAGAIDEN2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x9BD9, 0x9BDC)),
    },
    BuiltinPatch {
        name: NINJAGAIDEN2_VC,
        game: "Ninja Gaiden II",
        rom_name: "Ninja Gaiden II - The Dark Sword of Chaos (USA) (Virtual Console)",
        source_crc: 0x75CE_6EE2,
        // The USA pack built from the Virtual Console's ROM: its code is the USA's but for an IRQ
        // latch and a call in bank 5 (the flashes toned down), none of the hack's places.
        bps: &[],
        pack_file: "ninjagaiden2-vc-widescreen.zxpk",
        options: NINJAGAIDEN2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x9BD9, 0x9BDC)),
    },
    BuiltinPatch {
        name: NINJAGAIDEN2_SAMPLE,
        game: "Ninja Gaiden II",
        rom_name: "Ninja Gaiden - Episode II - The Dark Sword of Chaos (USA) (Sample) (1990-01-18)",
        source_crc: 0x7D5F_149B,
        // The USA pack built from the January 1990 sample: its fixed banks, its layouts and the
        // hack's bank 4 places are the USA's (the differences are in other banks' code and data).
        bps: &[],
        pack_file: "ninjagaiden2-sample-widescreen.zxpk",
        options: NINJAGAIDEN2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x9BD9, 0x9BDC)),
    },
    BuiltinPatch {
        name: NINJAGAIDEN2_EUROPE,
        game: "Ninja Gaiden II",
        rom_name: "Shadow Warriors II - Ninja Gaiden II (Europe)",
        source_crc: 0xBC25_A18B,
        // The USA pack built for the European code (PAL): the same code and RAM, bank 4 past
        // $9700 $11 bytes earlier, bank 14 6 bytes later, bank 15 3 earlier (`ninjagaiden2wide`,
        // `tools/build.py`, -D EUROPE). The play loop's wait at $9BC8.
        bps: &[],
        pack_file: "ninjagaiden2-europe-widescreen.zxpk",
        options: NINJAGAIDEN2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x9BC8, 0x9BCB)),
    },
    BuiltinPatch {
        name: NINJAGAIDEN2_JAPAN,
        game: "Ninja Gaiden II",
        rom_name: "Ninja Ryuuken Den II - Ankoku no Jashin Ken (Japan)",
        source_crc: 0x7BF8_A890,
        // The USA pack built for the Japanese code: the same RAM, bank 4 past $9700 $18 bytes
        // earlier, the fixed banks rearranged (the play loop in bank 14), each place found by its
        // code (`ninjagaiden2wide`, `tools/build.py`, -D JAPAN). The play loop's wait at $9BC1.
        bps: &[],
        pack_file: "ninjagaiden2-japan-widescreen.zxpk",
        options: NINJAGAIDEN2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x9BC1, 0x9BC4)),
    },
    BuiltinPatch {
        name: DRAGONWARRIOR3_USA,
        game: "Dragon Warrior III",
        rom_name: "Dragon Warrior III (USA)",
        source_crc: 0xA86A_5318,
        // A hack pack (`dragonwarrior3wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/dragonwarrior3.rs`: every map's cells from the game's map data). The
        // main loop waits for the NMI at $C344 (CMP $06D2 / BEQ): the overclock ends at that wait.
        bps: &[],
        pack_file: "dragonwarrior3-widescreen.zxpk",
        options: DRAGONWARRIOR3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC344, 0xC348)),
    },
    BuiltinPatch {
        name: DRAGONQUEST3_JAPAN,
        game: "Dragon Warrior III",
        rom_name: "Dragon Quest III - Soshite Densetsu e... (Japan)",
        source_crc: 0xA49B_48B8,
        // The USA hack built for the Japanese code (`dragonwarrior3wide`, `tools/build.py --pack`,
        // -D JAPAN): the same map, people and field code and RAM, moved; its own NMI hooks
        // (`$C967`, `$C972`). The margins are the decoder's (its overworld rows 4 bytes on).
        bps: &[],
        pack_file: "dragonquest3-japan-widescreen.zxpk",
        options: DRAGONWARRIOR3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC344, 0xC348)),
    },
    BuiltinPatch {
        name: DRAGONQUEST3_JAPAN_REV1,
        game: "Dragon Warrior III",
        rom_name: "Dragon Quest III - Soshite Densetsu e... (Japan) (Rev 1)",
        source_crc: 0x8695_01CA,
        // The USA hack built for the Japanese code (`dragonwarrior3wide`, `tools/build.py --pack`,
        // -D JAPAN -D REV1): the same map, people and field code and RAM, moved; its own NMI hooks
        // (`$C967`, `$C972`). The margins are the decoder's (its overworld rows 4 bytes on).
        bps: &[],
        pack_file: "dragonquest3-japan-rev1-widescreen.zxpk",
        options: DRAGONWARRIOR3_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC344, 0xC348)),
    },
    BuiltinPatch {
        name: DRAGONWARRIOR4_USA,
        game: "Dragon Warrior IV",
        rom_name: "Dragon Warrior IV (USA)",
        source_crc: 0x506E_259D,
        // A hack pack (`dragonwarrior4wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core (in both fixed banks of the MMC1 SUROM halves where
        // the code is shared). The margins are the margin decoder's (`wide_decode/dragonwarrior4.rs`:
        // the town decoded in PRG-RAM, the overworld's runs in bank $0B). The main loop waits for the
        // NMI at $FF77 (NOP / NOP / INC $12 / CMP $050C / BEQ): the overclock ends at that wait.
        bps: &[],
        pack_file: "dragonwarrior4-widescreen.zxpk",
        options: DRAGONWARRIOR4_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFF77, 0xFF7F)),
    },
    BuiltinPatch {
        name: DRAGONQUEST4_JAPAN,
        game: "Dragon Warrior IV",
        rom_name: "Dragon Quest IV - Michibikareshi Monotachi (Japan)",
        source_crc: 0x2DD7_1ACB,
        // The Japanese build's own pack (`dragonwarrior4wide`, `tools/build.py`, `JAPAN_PLACES` and
        // `-D JAPAN`: the object pass and the people's drawing $1D bytes on, the town's exit $0D
        // back), the same options; its Rev 1 takes the same pack. The decoder's map code $0D back.
        bps: &[],
        pack_file: "dragonquest4-japan-widescreen.zxpk",
        options: DRAGONWARRIOR4_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFF77, 0xFF7F)),
    },
    BuiltinPatch {
        name: DRAGONQUEST4_JAPAN_REV1,
        game: "Dragon Warrior IV",
        rom_name: "Dragon Quest IV - Michibikareshi Monotachi (Japan) (Rev 1)",
        source_crc: 0x0794_F2A5,
        // Rev 1: every place of the Japanese pack the same.
        bps: &[],
        pack_file: "dragonquest4-japan-widescreen.zxpk",
        options: DRAGONWARRIOR4_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFF77, 0xFF7F)),
    },
    BuiltinPatch {
        name: DESTINYEMPEROR_USA,
        game: "Destiny of an Emperor",
        rom_name: "Destiny of an Emperor (USA)",
        source_crc: 0xA558_FB52,
        // A hack pack (`destinyofanemperorwide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core (MMC1, bank 15 fixed at $C000). The
        // margins are the margin decoder's (`wide_decode/destinyemperor.rs`: the world's grid of
        // screens in bank 9). The game is a scheduler of four tasks (`$20,X`); with no task ready
        // it loops at $C003-$C018, the JMP $C003 at $C016 reached only then: the overclock ends there.
        bps: &[],
        pack_file: "destinyofanemperor-widescreen.zxpk",
        options: DESTINYEMPEROR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC016, 0xC018)),
    },
    BuiltinPatch {
        name: TENCHIOKURAU_JAPAN,
        game: "Destiny of an Emperor",
        rom_name: "Tenchi o Kurau (Japan)",
        source_crc: 0x1AC7_01B5,
        // The Japanese build's own pack (`destinyofanemperorwide`, `tools/build.py`, `JAPAN_REV0`
        // and `-D JAPAN`): the same engine, its places moved; the decoder's `JAPAN` tables.
        bps: &[],
        pack_file: "tenchiokurau-japan-widescreen.zxpk",
        options: DESTINYEMPEROR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC016, 0xC018)),
    },
    BuiltinPatch {
        name: TENCHIOKURAU_JAPAN_REV1,
        game: "Destiny of an Emperor",
        rom_name: "Tenchi o Kurau (Japan) (Rev 1)",
        source_crc: 0x637A_7ACB,
        // Rev 1: the Japanese places but bank 14's, moved again (`JAPAN_REV1`, `-D REV1`).
        bps: &[],
        pack_file: "tenchiokurau-japan-rev1-widescreen.zxpk",
        options: DESTINYEMPEROR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC016, 0xC018)),
    },
    BuiltinPatch {
        name: BATTLEOFOLYMPUS_USA,
        game: "The Battle of Olympus",
        rom_name: "Battle of Olympus, The (USA)",
        source_crc: 0x6B53_006A,
        // A hack pack (`battleofolympuswide`, `tools/build.py --pack`): the code in the zone fantome,
        // the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/battleofolympus.rs`: the room's map the game keeps in RAM at $0500). The main
        // loop runs the frame's logic after its wait for the NMI at $D42B (LDA $20 / BEQ): the
        // overclock ends at that wait.
        bps: &[],
        pack_file: "battleofolympus-widescreen.zxpk",
        options: BATTLEOFOLYMPUS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xD42B, 0xD42E)),
    },
    BuiltinPatch {
        name: BATTLEOFOLYMPUS_EUROPE,
        game: "The Battle of Olympus",
        rom_name: "Battle of Olympus, The (Europe)",
        source_crc: 0xA975_67A4,
        // The USA pack's code for the European build (PAL), its fixed bank moved (`-D EUROPE`, the
        // places in `tools/build.py`); the same margin decoder. Its wait for the NMI is at $D43F.
        bps: &[],
        pack_file: "battleofolympus-widescreen-europe.zxpk",
        options: BATTLEOFOLYMPUS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xD43F, 0xD442)),
    },
    BuiltinPatch {
        name: BATTLEOFOLYMPUS_JAPAN,
        game: "The Battle of Olympus",
        rom_name: "Olympus no Tatakai (Japan)",
        source_crc: 0x03D5_6CF7,
        // The USA pack's code for the Japanese build (`-D JAPAN`): its fixed bank and bank 0 moved,
        // its zero page from $75 up four bytes higher (the places in `tools/build.py`); the same
        // margin decoder. Its wait for the NMI is at $D42A.
        bps: &[],
        pack_file: "battleofolympus-widescreen-japan.zxpk",
        options: BATTLEOFOLYMPUS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xD42A, 0xD42D)),
    },
    BuiltinPatch {
        name: RYGAR_USA,
        game: "Rygar",
        rom_name: "Rygar (USA)",
        source_crc: 0xB378_3F2A,
        // A hack pack (`rygarwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/rygar.rs`: the game's strip routine $C1D4 run in a sandbox). The game runs
        // everything in its NMI; the reset ends in JMP $C08F to itself: the overclock ends there.
        bps: &[],
        pack_file: "rygar-widescreen.zxpk",
        options: RYGAR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xC08F, 0xC092)),
    },
    BuiltinPatch {
        name: RYGAR_USA_REV1,
        game: "Rygar",
        rom_name: "Rygar (USA) (Rev 1)",
        source_crc: 0x37C4_74D5,
        // Rev 1: two bytes differ from the USA build (bank 3 $9DBE, the fixed bank's table $D04C),
        // none of them in a hooked or checked place: the USA pack, taken by its signatures.
        // A hack pack (`rygarwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/rygar.rs`: the game's strip routine $C1D4 run in a sandbox). The game runs
        // everything in its NMI; the reset ends in JMP $C08F to itself: the overclock ends there.
        bps: &[],
        pack_file: "rygar-widescreen.zxpk",
        options: RYGAR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xC08F, 0xC092)),
    },
    BuiltinPatch {
        name: RYGAR_EUROPE,
        game: "Rygar",
        rom_name: "Rygar (Europe)",
        source_crc: 0x8F19_7B0A,
        // Its own pack (PAL) of the USA's code, ported by role (`rygarwide/tools/build.py`): the
        // fixed bank moved by six bytes from $C15B (the tasks' words, banks and the strip routine
        // $C1DA, the decoder's), the count of the area's enemies at bank 6 $90FA. Its tasks' loop
        // has no budget: no_slowdown keeps the enemies' budget only.
        bps: &[],
        pack_file: "rygar-europe-widescreen.zxpk",
        options: RYGAR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xC08F, 0xC092)),
    },
    BuiltinPatch {
        name: RYGAR_JAPAN,
        game: "Rygar",
        rom_name: "Argos no Senshi (Japan)",
        source_crc: 0xE1B2_60DA,
        // Its own pack of the USA's code, ported by role: the generator's edge and spawn one byte
        // earlier (bank 6 $AB7D, $AB96), the count of the area's enemies at bank 6 $909A, the stops'
        // tables at bank 5 $A5E6; the strip routine at the USA's $C1D4 (the USA decoder).
        bps: &[],
        pack_file: "rygar-japan-widescreen.zxpk",
        options: RYGAR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xC08F, 0xC092)),
    },
    BuiltinPatch {
        name: METALGEAR_USA,
        game: "Metal Gear",
        rom_name: "Metal Gear (USA)",
        source_crc: 0x8174_31EC,
        // A hack pack (`metalgearwide`, `tools/build.py --pack`): the code in the zone fantome; the
        // core is the reset vector (the margin asked for once, `margin_at_reset`) and the checks,
        // every frame hook its option's component (none runs with every option off). The margins
        // are the margin decoder's
        // (`wide_decode/metalgear.rs`: the rooms left and right, from the game's room data). The
        // game runs in its NMI; the reset ends in `JMP $C069` to itself: the overclock ends there.
        bps: &[],
        pack_file: "metalgear-widescreen.zxpk",
        options: METALGEAR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC069, 0xC06C)),
    },
    BuiltinPatch {
        name: METALGEAR_EUROPE,
        game: "Metal Gear",
        rom_name: "Metal Gear (Europe)",
        source_crc: 0x84C4_A12E,
        // The USA hack built for the European ROM (`metalgearwide`, `tools/build.py`, PAL): banks
        // 0-6 at the USA's places, the fixed bank's places moved (`EUROPE_PLACES`, `-D EUROPE`).
        // The room data is the USA's: the same decoder. The reset ends in `JMP $C044` to itself.
        bps: &[],
        pack_file: "metalgear-europe-widescreen.zxpk",
        options: METALGEAR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC044, 0xC047)),
    },
    BuiltinPatch {
        name: METALGEAR_JAPAN,
        game: "Metal Gear",
        rom_name: "Metal Gear (Japan)",
        source_crc: 0x805F_81BC,
        // The USA hack built for the Japanese original (`metalgearwide`, `tools/build.py`): the
        // same code at other places in every bank (`JAPAN_PLACES`, `-D JAPAN`); the decoder's
        // bank 4 tables moved (`METALGEAR_JAPAN`). The reset ends in `JMP $C056` to itself.
        bps: &[],
        pack_file: "metalgear-japan-widescreen.zxpk",
        options: METALGEAR_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC056, 0xC059)),
    },
    BuiltinPatch {
        name: RCPROAM_USA,
        game: "R.C. Pro-Am",
        rom_name: "R.C. Pro-Am (USA)",
        source_crc: 0xDD06_2F9C,
        // A hack pack (`rcproamwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/rcproam.rs`: the track from its own map). A race's frame runs in the NMI;
        // the game then waits for the next one at $A3E8 (JMP $A3E8), which the pack makes a jump
        // to its code: after its own drawing it spins at $2000 (JMP $2000), where the overclock
        // ends.
        bps: &[],
        pack_file: "rcproam-widescreen.zxpk",
        options: RCPROAM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x2000, 0x2002)),
    },
    BuiltinPatch {
        name: RCPROAM_EUROPE,
        game: "R.C. Pro-Am",
        rom_name: "R.C. Pro-Am (Europe)",
        source_crc: 0xE5A9_72BE,
        // The USA's pack built for the European build (PAL, AxROM: the same code, bank 0 from
        // $A2xx on 3 to 8 bytes further; no_slowdown on the music's call, the race frame's tail
        // calling no bumps there). Its margins: the decoder's `EUROPE` tables.
        bps: &[],
        pack_file: "rcproam-europe-widescreen.zxpk",
        options: RCPROAM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x2000, 0x2002)),
    },
    BuiltinPatch {
        name: RCPROAM_USA_REV1,
        game: "R.C. Pro-Am",
        rom_name: "R.C. Pro-Am (USA) (Rev 1)",
        source_crc: 0xAAED_295C,
        // The pack ported to Rev 1 (MMC1, 32 KiB of PRG, CHR-ROM): its race frame rewritten
        // (the sprite builder called directly at $9BF8, its lists by frame alone, $EE00/$EE6D),
        // the hooks at their Rev 1 places; the decoder's `REV1` tables (the cells' halves
        // inline, $DC7D).
        bps: &[],
        pack_file: "rcproam-rev1-widescreen.zxpk",
        options: RCPROAM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x2000, 0x2002)),
    },
    BuiltinPatch {
        name: RCPROAM_EUROPE_REV1,
        game: "R.C. Pro-Am",
        rom_name: "R.C. Pro-Am (Europe) (Rev 1)",
        source_crc: 0x4693_1EA0,
        // The Rev 1 pack built for the European Rev 1 (PAL, MMC1): 5 bytes further from $A0xx
        // on; no_slowdown on the music's call (the bumps run before the split there).
        bps: &[],
        pack_file: "rcproam-europe-rev1-widescreen.zxpk",
        options: RCPROAM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x2000, 0x2002)),
    },
    BuiltinPatch {
        name: GAUNTLET_USA,
        game: "Gauntlet",
        rom_name: "Gauntlet (USA)",
        source_crc: 0xEC96_8C51,
        // A hack pack (`gauntletwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core, every per-frame hook in its option's component.
        // The margins are the margin decoder's (`wide_decode/gauntlet.rs`: the room, which the
        // game keeps whole in its four nametables). The room frame waits for the NMI's frame count
        // at $C48E (CMP $05 / BEQ): the overclock ends at that wait.
        bps: &[],
        pack_file: "gauntlet-widescreen.zxpk",
        options: GAUNTLET_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC48E, 0xC490)),
    },
    BuiltinPatch {
        name: GAUNTLET_USA_UNL,
        game: "Gauntlet",
        rom_name: "Gauntlet (USA) (Unl)",
        source_crc: 0xCD50_A092,
        // The unlicensed Tengen build: the same code at every place the hack uses (bank 7's title
        // data and the CHR differ), its own pack of the same sources (`BUILDS`).
        bps: &[],
        pack_file: "gauntlet-unl-widescreen.zxpk",
        options: GAUNTLET_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC48E, 0xC490)),
    },
    BuiltinPatch {
        name: DOUBLEDRAGON_USA,
        game: "Double Dragon",
        rom_name: "Double Dragon (USA)",
        source_crc: 0x0F1C_C048,
        // A hack pack (`doubledragonwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/doubledragon.rs`: the stage's screens from the game's screen data). The main
        // loop waits for the NMI at $E656 (LDA $0107 / BNE): the overclock ends at that wait.
        bps: &[],
        pack_file: "doubledragon-widescreen.zxpk",
        options: DOUBLEDRAGON_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE656, 0xE65A)),
    },
    BuiltinPatch {
        name: DOUBLEDRAGON_JAPAN,
        game: "Double Dragon",
        rom_name: "Double Dragon - Sou Setsu Ryuu (Japan)",
        source_crc: 0x6DCE_4B23,
        // The USA's pack, taken by its signatures: the Japanese build has the USA's code where the
        // hack hooks and checks (its PRG differs in 4 bytes, the title's); the same decoder.
        bps: &[],
        pack_file: "doubledragon-widescreen.zxpk",
        options: DOUBLEDRAGON_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE656, 0xE65A)),
    },
    BuiltinPatch {
        name: DOUBLEDRAGON_EUROPE,
        game: "Double Dragon",
        rom_name: "Double Dragon (Europe)",
        source_crc: 0xA1A0_C13F,
        // The European build (PAL): the USA's code moved (`doubledragonwide`, `tools/build.py`,
        // `EUROPE_PLACES`, `-D EUROPE`), a PAL pack; the same decoder. Its main loop waits at $E66F.
        bps: &[],
        pack_file: "doubledragon-europe-widescreen.zxpk",
        options: DOUBLEDRAGON_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE66F, 0xE673)),
    },
    BuiltinPatch {
        name: DOUBLEDRAGON_EUROPE_VC,
        game: "Double Dragon",
        rom_name: "Double Dragon (Europe) (Virtual Console)",
        source_crc: 0x6F76_49BD,
        // The Virtual Console release of the European build: the same code with an NTSC header (its
        // delay table differs, 4 bytes), the European pack's code in an NTSC pack.
        bps: &[],
        pack_file: "doubledragon-europe-vc-widescreen.zxpk",
        options: DOUBLEDRAGON_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE66F, 0xE673)),
    },
    BuiltinPatch {
        name: DOUBLEDRAGON_JAPAN_BETA,
        game: "Double Dragon",
        rom_name: "Double Dragon - Sou Setsu Ryuu (Japan) (Beta)",
        source_crc: 0x4146_2D21,
        // The Japanese prototype: an earlier program, its routines found by role (`doubledragonwide`,
        // `tools/build.py`, `BETA_PLACES`, `-D BETA`); the decoder with its animated places' tables
        // moved. Its main loop waits at $E604.
        bps: &[],
        pack_file: "doubledragon-japan-beta-widescreen.zxpk",
        options: DOUBLEDRAGON_BETA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE604, 0xE608)),
    },
    BuiltinPatch {
        name: LITTLENEMO_USA,
        game: "Little Nemo - The Dream Master",
        rom_name: "Little Nemo - The Dream Master (USA)",
        source_crc: 0x5B4B_6056,
        // A hack pack (`littlenemowide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/littlenemo.rs`: the dream's screens from the game's map). The core is the
        // reset vector alone (the margin asked for once); every other part is an option's
        // component. The game runs its logic in tasks; the scheduler waits for the NMI at $FC33
        // (LDA $13 / BEQ): the overclock ends at that wait.
        bps: &[],
        pack_file: "littlenemo-widescreen.zxpk",
        options: LITTLENEMO_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFC33, 0xFC36)),
    },
    BuiltinPatch {
        name: LITTLENEMO_EUROPE,
        game: "Little Nemo - The Dream Master",
        rom_name: "Little Nemo - The Dream Master (Europe)",
        source_crc: 0xE0FF_FBD2,
        // The USA's pack ported (`littlenemowide`, BUILDS): PAL, the fixed bank's places 4 to 5 bytes
        // down, the zero page one byte lower from $7B up; the scheduler's wait at $FC2E.
        bps: &[],
        pack_file: "littlenemo-europe-widescreen.zxpk",
        options: LITTLENEMO_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFC2E, 0xFC31)),
    },
    BuiltinPatch {
        name: LITTLENEMO_JAPAN,
        game: "Little Nemo - The Dream Master",
        rom_name: "Pajama Hero - Nemo (Japan)",
        source_crc: 0x3BE9_1A23,
        // The USA's pack ported (`littlenemowide`, BUILDS): the fixed bank's places 2 to 3 bytes up
        // (the title's 7), the zero page one byte lower from $7B up; the scheduler's wait at $FC35.
        bps: &[],
        pack_file: "pajamahero-japan-widescreen.zxpk",
        options: LITTLENEMO_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFC35, 0xFC38)),
    },
    BuiltinPatch {
        name: GOONIES2_USA,
        game: "The Goonies II",
        rom_name: "Goonies II, The (USA)",
        source_crc: 0x9995_77B6,
        // A hack pack (`goonies2wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/goonies2.rs`: the ring of two nametables, limited to the area). The game's
        // logic runs in its NMI; the main loop stirs a random number until the next one ($C072:
        // LDA $02 / SEC / ADC $0F / STA $0F / JMP $C072): the overclock ends there.
        bps: &[],
        pack_file: "goonies2-widescreen.zxpk",
        options: GOONIES2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC072, 0xC079)),
    },
    BuiltinPatch {
        name: GOONIES2_EUROPE,
        game: "The Goonies II",
        rom_name: "Goonies II, The (Europe)",
        source_crc: 0x8897_A8F1,
        // The USA pack built for the European code (PAL, `goonies2wide`, `tools/build.py`, -D
        // EUROPE): banks 0 and 2 and the RAM the USA's, the fixed bank 7 bytes later from $C0BD
        // on (the NMI's last call $C484, the camera's copy $E062, the pause test $E3C7). The main
        // loop's wait at $C072, as in the USA build.
        bps: &[],
        pack_file: "goonies2-europe-widescreen.zxpk",
        options: GOONIES2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC072, 0xC079)),
    },
    BuiltinPatch {
        name: GOONIES2_JAPAN,
        game: "The Goonies II",
        rom_name: "Goonies 2 - Fratelli Saigo no Chousen (Japan)",
        source_crc: 0x92F0_4530,
        // The USA pack built for the Japanese code (`goonies2wide`, `tools/build.py`, -D JAPAN):
        // banks 0 and 2 and the RAM the USA's, the fixed bank $BA to $BE bytes earlier from $CE00
        // on (the camera's copy $DF9D, the pause test $E302), bank 6's shots and blast $0A earlier
        // ($91B6, $921B). The main loop's wait at $C072, as in the USA build.
        bps: &[],
        pack_file: "goonies2-japan-widescreen.zxpk",
        options: GOONIES2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC072, 0xC079)),
    },
    BuiltinPatch {
        name: BUCKYOHARE_USA,
        game: "Bucky O'Hare",
        rom_name: "Bucky O'Hare (USA)",
        source_crc: 0xE19E_E99C,
        // A hack pack (`buckyoharewide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/buckyohare.rs`: a horizontal area's screens from the game's layouts). The
        // game's logic runs in its NMI; the reset ends in a loop that only waits (JMP $FB83): the
        // overclock ends there.
        bps: &[],
        pack_file: "buckyohare-widescreen.zxpk",
        options: BUCKYOHARE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFB83, 0xFB85)),
    },
    BuiltinPatch {
        name: BUCKYOHARE_EUROPE,
        game: "Bucky O'Hare",
        rom_name: "Bucky O'Hare (Europe)",
        source_crc: 0x6720_ABAC,
        // The USA build's pack in PAL (`BUILDS` of `buckyoharewide/tools/build.py`): the same
        // source lines of the disassembly (its VER_EUR build), the fixed banks 2 bytes further
        // from $D158 on, the level lists further in bank 8. The waiting loop at $FB85.
        bps: &[],
        pack_file: "buckyohare-europe-widescreen.zxpk",
        options: BUCKYOHARE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFB85, 0xFB87)),
    },
    BuiltinPatch {
        name: BUCKYOHARE_JAPAN,
        game: "Bucky O'Hare",
        rom_name: "Bucky O'Hare (Japan)",
        source_crc: 0x26E8_2008,
        // The USA build's pack (`BUILDS` of `buckyoharewide/tools/build.py`, the disassembly's
        // VER_JPN build): every place the same but the level lists in bank 8.
        bps: &[],
        pack_file: "buckyohare-japan-widescreen.zxpk",
        options: BUCKYOHARE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFB83, 0xFB85)),
    },
    BuiltinPatch {
        name: SUPERC_USA,
        game: "Super C",
        rom_name: "Super C (USA)",
        source_crc: 0x305B_4E62,
        // A hack pack (`supercwide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core, in two groups (the frame and the sprites, the
        // enemies in the margins); the aids components of their own. The margins' background from
        // the level's screens through its layout grid (`wide_decode/superc.rs`), the enemies of
        // the horizontal levels 128 pixels past the screen at most.
        bps: &[],
        pack_file: "superc-usa-widescreen.zxpk",
        options: SUPERC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        // The main loop (the game runs in its NMI): INC $23 / LDA $23 / ADC $1B / STA $23 / JMP.
        idle_loop: Some((0xFB5C, 0xFB66)),
    },
    BuiltinPatch {
        name: SUPERC_WORLD,
        game: "Super C",
        rom_name: "Super C (World) (Contra Anniversary Collection)",
        source_crc: 0x6CA0_B45C,
        // The USA pack by its signatures: the same code; 38 bytes of bank 0's
        // title graphics differ, nowhere the hack or the decoder reads.
        bps: &[],
        pack_file: "superc-usa-widescreen.zxpk",
        options: SUPERC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFB5C, 0xFB66)),
    },
    BuiltinPatch {
        name: SUPERC_WORLD_KCS,
        game: "Super C",
        rom_name: "Super C (World) (Konami Collector's Series) (Unl)",
        source_crc: 0x6960_3DB7,
        // The USA pack by its signatures: the same code; 111 bytes of bank 0's
        // title graphics differ, nowhere the hack or the decoder reads.
        bps: &[],
        pack_file: "superc-usa-widescreen.zxpk",
        options: SUPERC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFB5C, 0xFB66)),
    },
    BuiltinPatch {
        name: PROBOTECTOR2_EUROPE,
        game: "Super C",
        rom_name: "Probotector II - Return of the Evil Forces (Europe)",
        source_crc: 0x37A5_EB52,
        // The Super C pack ported (`supercwide`, `tools/build.py`, `-D PROBOTECTOR`), PAL: the
        // same code, its fixed bank's routines and bank 4's list moved, each place found by its code.
        bps: &[],
        pack_file: "probotector2-europe-widescreen.zxpk",
        options: SUPERC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFB9F, 0xFBA9)),
    },
    BuiltinPatch {
        name: PROBOTECTOR2_WORLD,
        game: "Super C",
        rom_name: "Probotector II - Return of the Evil Forces (World) (Contra Anniversary Collection)",
        source_crc: 0x54BC_F00C,
        // The Europe build's pack by its signatures: 19 bytes of bank 0's title differ.
        bps: &[],
        pack_file: "probotector2-europe-widescreen.zxpk",
        options: SUPERC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFB9F, 0xFBA9)),
    },
    BuiltinPatch {
        name: SUPERCONTRA_JAPAN,
        game: "Super C",
        rom_name: "Super Contra (Japan)",
        source_crc: 0xB125_0D0C,
        // The Super C pack ported (`-D JAPAN`): its fixed bank's routines moved, bank 3's
        // background lookup too; each place found by its code.
        bps: &[],
        pack_file: "supercontra-japan-widescreen.zxpk",
        options: SUPERC_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFB20, 0xFB2A)),
    },
    BuiltinPatch {
        name: GREMLINS2_USA,
        game: "Gremlins 2 - The New Batch",
        rom_name: "Gremlins 2 - The New Batch (USA)",
        source_crc: 0x0ED9_6F42,
        // A hack pack (`gremlins2wide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/gremlins2.rs`: the stage's screens from the game's map). The main loop
        // waits for the NMI at $C303 (JSR $C1C7, the random number stirred, / LDA $F0 / BMI): the
        // overclock ends at that wait.
        bps: &[],
        pack_file: "gremlins2-widescreen.zxpk",
        options: GREMLINS2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC303, 0xC308)),
    },
    BuiltinPatch {
        name: GREMLINS2_EUROPE,
        game: "Gremlins 2 - The New Batch",
        rom_name: "Gremlins 2 - The New Batch (Europe)",
        source_crc: 0x2B20_B022,
        // The USA pack for the PAL build (`BUILDS` in `tools/build.py`, `-D EUROPE`): the same code,
        // the fixed bank's from $C900 and from $DA00 on 12 bytes earlier, its reset 3 bytes later.
        bps: &[],
        pack_file: "gremlins2-europe-widescreen.zxpk",
        options: GREMLINS2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC303, 0xC308)),
    },
    BuiltinPatch {
        name: GREMLINS2_EUROPE_BETA,
        game: "Gremlins 2 - The New Batch",
        rom_name: "Gremlins 2 - The New Batch (Europe) (Beta)",
        source_crc: 0x8BDD_3D93,
        // The Europe pack, taken by its signatures: the Europe build's code at every place the
        // hack uses (PAL).
        bps: &[],
        pack_file: "gremlins2-europe-widescreen.zxpk",
        options: GREMLINS2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC303, 0xC308)),
    },
    BuiltinPatch {
        name: GREMLINS2_JAPAN,
        game: "Gremlins 2 - The New Batch",
        rom_name: "Gremlin 2 - Shinshu Tanjou (Japan)",
        source_crc: 0x0897_021B,
        // The USA pack for the Japanese build (mapper 69, Sunsoft FME-7; `BUILDS` in
        // `tools/build.py`, `-D JAPAN`): the same program and RAM, its main loop and fixed bank
        // moved (the NMI's FME-7 IRQ writes first), bank 10 10 bytes later. Its wait for the
        // NMI is the USA's, at the same place.
        bps: &[],
        pack_file: "gremlins2-japan-widescreen.zxpk",
        options: GREMLINS2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC303, 0xC308)),
    },
    BuiltinPatch {
        name: GREMLINS2_USA_BETA,
        game: "Gremlins 2 - The New Batch",
        rom_name: "Gremlins 2 - The New Batch (USA) (Beta)",
        source_crc: 0xDCEC_4A59,
        // The USA pack for the beta (`BUILDS` in `tools/build.py`, `-D BETA`): the same program
        // reworked in places (47 % of the USA's 16-byte code windows found as they are, its
        // fixed bank's $C000 code 43 %), every place of the hack found by its code's context; its
        // own main loop, a sprite page without the full flag. It waits for the NMI at $C2EA (JSR
        // $C1AD, the random number stirred, / LDA $F0 / BMI).
        bps: &[],
        pack_file: "gremlins2-beta-widescreen.zxpk",
        options: GREMLINS2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC2EA, 0xC2EF)),
    },
    BuiltinPatch {
        name: TMNT_USA,
        game: "Teenage Mutant Ninja Turtles",
        rom_name: "Teenage Mutant Ninja Turtles (USA)",
        source_crc: 0xEE92_1D8E,
        // A hack pack (`tmntwide`, `tools/build.py --pack`): the code in the zone fantome, the hooks
        // checked and applied by the core. The margins are the margin decoder's (`wide_decode/tmnt.rs`:
        // the game's own column routines run in a sandbox). The game's logic runs in its NMI; the main
        // loop is an RNG loop at $C395-$C3A2: the overclock ends there.
        bps: &[],
        pack_file: "tmnt-widescreen.zxpk",
        options: TMNT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC395, 0xC3A2)),
    },
    BuiltinPatch {
        name: TMNT_EUROPE,
        game: "Teenage Mutant Hero Turtles",
        rom_name: "Teenage Mutant Hero Turtles (Europe)",
        source_crc: 0x00AD_1189,
        // The USA pack's code, built for the European builds (PAL; their fixed bank's code from
        // $C460 moved by 29 bytes, from $E300 by 31: `tmntwide/tools/build.py`, `-D EUROPE`); the
        // three take the same pack by its signatures.
        bps: &[],
        pack_file: "tmnt-widescreen-europe.zxpk",
        options: TMNT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC395, 0xC3A2)),
    },
    BuiltinPatch {
        name: TMNT_EUROPE_VC,
        game: "Teenage Mutant Hero Turtles",
        rom_name: "Teenage Mutant Hero Turtles (Europe) (Virtual Console)",
        source_crc: 0x8010_7F84,
        // The USA pack's code, built for the European builds (PAL; their fixed bank's code from
        // $C460 moved by 29 bytes, from $E300 by 31: `tmntwide/tools/build.py`, `-D EUROPE`); the
        // three take the same pack by its signatures.
        bps: &[],
        pack_file: "tmnt-widescreen-europe.zxpk",
        options: TMNT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC395, 0xC3A2)),
    },
    BuiltinPatch {
        name: TMNT_ITALY,
        game: "Teenage Mutant Ninja Turtles",
        rom_name: "Teenage Mutant Ninja Turtles (Italy)",
        source_crc: 0x6F27_300B,
        // The USA pack's code, built for the European builds (PAL; their fixed bank's code from
        // $C460 moved by 29 bytes, from $E300 by 31: `tmntwide/tools/build.py`, `-D EUROPE`); the
        // three take the same pack by its signatures.
        bps: &[],
        pack_file: "tmnt-widescreen-europe.zxpk",
        options: TMNT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC395, 0xC3A2)),
    },
    BuiltinPatch {
        name: TMNT_JAPAN,
        game: "Teenage Mutant Ninja Turtles",
        rom_name: "Gekikame Ninja Den (Japan)",
        source_crc: 0x64A0_2715,
        // The USA pack's code, built for the Japanese build (NTSC; its code moved by pieces per
        // bank, `tmntwide/tools/build.py` `JAPAN_SHIFTS`, `-D JAPAN`); the Virtual Console build,
        // 11 bytes apart, none of them a place of the pack, takes the same pack by its signatures.
        bps: &[],
        pack_file: "tmnt-widescreen-japan.zxpk",
        options: TMNT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC395, 0xC3A2)),
    },
    BuiltinPatch {
        name: TMNT_JAPAN_VC,
        game: "Teenage Mutant Ninja Turtles",
        rom_name: "Gekikame Ninja Den (Japan) (Virtual Console)",
        source_crc: 0xAAE9_E72F,
        // The USA pack's code, built for the Japanese build (NTSC; its code moved by pieces per
        // bank, `tmntwide/tools/build.py` `JAPAN_SHIFTS`, `-D JAPAN`); the Virtual Console build,
        // 11 bytes apart, none of them a place of the pack, takes the same pack by its signatures.
        bps: &[],
        pack_file: "tmnt-widescreen-japan.zxpk",
        options: TMNT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC395, 0xC3A2)),
    },
    BuiltinPatch {
        name: IRONSWORD_USA,
        game: "IronSword - Wizards & Warriors II",
        rom_name: "IronSword - Wizards & Warriors II (USA)",
        source_crc: 0x2328_046E,
        // A hack pack (`ironswordwide`, `tools/build.py --pack`): the code in the zone fantome,
        // the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/ironsword.rs`: the room's map as the game's drawers read it). The game
        // runs its whole frame from its NMI (bank 0 $BA66, then $87B5, the status bar's split in
        // bank 1 $8BFF); it then waits for the next one at bank 0 $87F1 (JMP $87F1): the
        // overclock (no_slowdown's) ends there. The hack's code runs timeless ($5007 bit 6), each
        // hook giving back the game's cycles it stands in for: the game's frame timing and lag
        // are the original's at any margin.
        bps: &[],
        pack_file: "ironsword-widescreen.zxpk",
        options: IRONSWORD_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x87F1, 0x87F3)),
    },
    BuiltinPatch {
        name: IRONSWORD_EUROPE,
        game: "IronSword - Wizards & Warriors II",
        rom_name: "IronSword - Wizards & Warriors II (Europe)",
        source_crc: 0x694C_801F,
        // The USA pack built for the European build (PAL; `BUILDS` of `ironswordwide/tools/build.py`):
        // banks 2-6 and the RAM the same, so the same decoder; bank 0's places 11, 22 or 56 bytes
        // on, bank 1's sprite tables 39 bytes back. The game waits at bank 0 $87FC.
        bps: &[],
        pack_file: "ironsword-europe-widescreen.zxpk",
        options: IRONSWORD_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x87FC, 0x87FE)),
    },
    BuiltinPatch {
        name: GARGOYLESQUEST2_USA,
        game: "Gargoyle's Quest II",
        rom_name: "Gargoyle's Quest II (USA)",
        source_crc: 0xF0E9_971B,
        // A hack pack (`gargoylesquest2wide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/gargoylesquest2.rs`: the map's screens from the game's layouts). The game
        // runs tasks; its scheduler waits for one to be ready at $FEA4-$FEB7 (the NMI readies the
        // one waiting for the frame): the overclock ends at that wait.
        bps: &[],
        pack_file: "gargoylesquest2-widescreen.zxpk",
        options: GARGOYLESQUEST2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFEA4, 0xFEB9)),
    },
    BuiltinPatch {
        name: GARGOYLESQUEST2_EUROPE,
        game: "Gargoyle's Quest II",
        rom_name: "Gargoyle's Quest II (Europe)",
        source_crc: 0x86C4_95C6,
        // The USA build's pack in PAL (`BUILDS` of `gargoylesquest2wide/tools/build.py`): the same
        // code and tables at every place the hack uses (its sounds, speeds and text differ).
        bps: &[],
        pack_file: "gargoylesquest2-europe-widescreen.zxpk",
        options: GARGOYLESQUEST2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFEA4, 0xFEB9)),
    },
    BuiltinPatch {
        name: REDARREMER2_JAPAN,
        game: "Gargoyle's Quest II",
        rom_name: "Red Arremer II (Japan)",
        source_crc: 0x530B_CCB4,
        // The Japanese original's own pack (`-D JAPAN`, `JAPAN_PLACES`): bank 10 four bytes
        // earlier, the play loop 16 later, the fixed bank's last routines 1042 later; the
        // scheduler's wait at $FED4-$FEE7.
        bps: &[],
        pack_file: "redarremer2-japan-widescreen.zxpk",
        options: GARGOYLESQUEST2_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFED4, 0xFEE9)),
    },
    BuiltinPatch {
        name: VICE_USA,
        game: "Vice - Project Doom",
        rom_name: "Vice - Project Doom (USA)",
        source_crc: 0x7537_68A6,
        // A hack pack (`vicewide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/vice.rs`: the stage's map). The game's logic runs in its main loop, which
        // waits for the NMI at $E97B (LDA $0F / CMP $11 / BEQ): the overclock ends at that wait.
        bps: &[],
        pack_file: "vice-widescreen.zxpk",
        options: VICE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE97B, 0xE980)),
    },
    BuiltinPatch {
        name: VICE_JAPAN,
        game: "Vice - Project Doom",
        rom_name: "Gun-Dec (Japan)",
        source_crc: 0x619B_EA12,
        // Its own pack (`vicewide/tools/build.py`, its BUILDS): the code from $D58B to $DFD2 moved
        // down by 31 bytes (the crushing's test $DD09, the bank switch $DFA3), the rest at the USA
        // places; the decoder the USA one.
        bps: &[],
        pack_file: "vice-japan-widescreen.zxpk",
        options: VICE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xE97B, 0xE980)),
    },
    BuiltinPatch {
        name: WIZARDSANDWARRIORS_USA,
        game: "Wizards & Warriors",
        rom_name: "Wizards & Warriors (USA)",
        source_crc: 0x505F_9715,
        // A hack pack (`wizardsandwarriorswide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/wizardsandwarriors.rs`: the level's map as the game's drawers read it).
        // The game's logic runs in its NMI (the status bar's split included); the main loop
        // waits for the next one at bank 0 $82F5 (JMP $82F5): the overclock ends there.
        bps: &[],
        pack_file: "wizardsandwarriors-widescreen.zxpk",
        options: WIZARDSANDWARRIORS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x82F5, 0x82F7)),
    },
    BuiltinPatch {
        name: WIZARDSANDWARRIORS_REV1,
        game: "Wizards & Warriors",
        rom_name: "Wizards & Warriors (USA) (Rev 1)",
        source_crc: 0x2653_5EF5,
        // The same pack built for Rev 1 (`tools/build.py`, its BUILDS): bank 3's sprite builder
        // 12 bytes on, banks 0-2 and the map the same, so the same margin decoder and wait ($82F5).
        bps: &[],
        pack_file: "wizardsandwarriors-rev1-widescreen.zxpk",
        options: WIZARDSANDWARRIORS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x82F5, 0x82F7)),
    },
    BuiltinPatch {
        name: WIZARDSANDWARRIORS_EUROPE,
        game: "Wizards & Warriors",
        rom_name: "Wizards & Warriors (Europe)",
        source_crc: 0x5E6D_9975,
        // The same pack built for the PAL release (`tools/build.py`, its BUILDS): bank 2 (the
        // map) the same, so the same margin decoder; bank 0 and bank 3 moved, the frame's
        // main loop's wait at bank 0 $82CF.
        bps: &[],
        pack_file: "wizardsandwarriors-europe-widescreen.zxpk",
        options: WIZARDSANDWARRIORS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x82CF, 0x82D1)),
    },
    BuiltinPatch {
        name: WIZARDSANDWARRIORS_JAPAN,
        game: "Wizards & Warriors",
        rom_name: "Densetsu no Kishi Elrond (Japan)",
        source_crc: 0xA72F_DE03,
        // The same pack ported to the Japanese release (`tools/build.py`, its BUILDS): the same
        // engine with its RAM and every routine moved, found by aligning the instruction
        // sequences; its own layout in the margin decoder; the main loop's wait at bank 0 $8319.
        bps: &[],
        pack_file: "wizardsandwarriors-japan-widescreen.zxpk",
        options: WIZARDSANDWARRIORS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x8319, 0x831B)),
    },
    BuiltinPatch {
        name: WIZARDSANDWARRIORS_BETA,
        game: "Wizards & Warriors",
        rom_name: "Tale-EnE (Japan) (Beta)",
        source_crc: 0xA8B1_D1D1,
        // The same pack ported to the beta (`tools/build.py`, its BUILDS): the USA build's RAM,
        // its routines moved; its own tables in the margin decoder; the main loop's wait at $82F8.
        bps: &[],
        pack_file: "wizardsandwarriors-beta-widescreen.zxpk",
        options: WIZARDSANDWARRIORS_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0x82F8, 0x82FA)),
    },
    BuiltinPatch {
        name: POWERBLADE_USA,
        game: "Power Blade",
        rom_name: "Power Blade (USA)",
        source_crc: 0x5CF5_36F4,
        // A hack pack (`powerbladewide`, `tools/build.py --pack`): the code in the zone fantome, the
        // hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/powerblade.rs`: the sector's screens from the game's screen data). The game
        // runs in its NMI; the reset ends in its main loop at $F1FF (INC $22 / LDA $22 / ADC $1B /
        // STA $22 / JMP $F1FF), which only stirs $22 between two NMIs: the overclock ends there.
        bps: &[],
        pack_file: "powerblade-widescreen.zxpk",
        options: POWERBLADE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF1FF, 0xF209)),
    },
    BuiltinPatch {
        name: POWERBLADE_EUROPE,
        game: "Power Blade",
        rom_name: "Power Blade (Europe)",
        source_crc: 0xD0DF_525E,
        // The European build (PAL): the USA's code at every place the hack uses but in the NMI,
        // rewritten from $F245 on (its places 9 bytes on): its own PAL pack of the same sources
        // (`powerbladewide`, `tools/build.py`, `EUROPE_PLACES`, `-D EUROPE`); the decoder's tables
        // are the USA's. The main loop at $F1FF, as the USA's.
        bps: &[],
        pack_file: "powerblade-europe-widescreen.zxpk",
        options: POWERBLADE_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF1FF, 0xF209)),
    },
    BuiltinPatch {
        name: CLASHATDEMONHEAD_USA,
        game: "Clash at Demonhead",
        rom_name: "Clash at Demonhead (USA)",
        source_crc: 0x82AF_A828,
        // A hack pack (`clashatdemonheadwide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/clashatdemonhead.rs`: the area's screens from the game's own map). The
        // main loop waits for the NMI at $FF28 (CMP $20 / BEQ): the overclock ends at that wait.
        bps: &[],
        pack_file: "clashatdemonhead-widescreen.zxpk",
        options: CLASHATDEMONHEAD_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen fantome: more than 4 KiB of code shown, the extension at $5000-$5FFF.
        zone_data: false,
        idle_loop: Some((0xFF28, 0xFF2B)),
    },
    BuiltinPatch {
        name: CLASHATDEMONHEAD_JAPAN,
        game: "Clash at Demonhead",
        rom_name: "Dengeki - Big Bang! (Japan)",
        source_crc: 0x23BF_0507,
        // The USA hack built for the Japanese code (`clashatdemonheadwide`, `tools/build.py
        // --pack`, -D JAPAN: the play loop, the route map and the new game moved; banks 4 and 5,
        // the fixed bank's code the hack uses, the RAM and the map's tables as the USA's).
        bps: &[],
        pack_file: "clashatdemonhead-japan-widescreen.zxpk",
        options: CLASHATDEMONHEAD_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen fantome: more than 4 KiB of code shown, the extension at $5000-$5FFF.
        zone_data: false,
        idle_loop: Some((0xFF28, 0xFF2B)),
    },
    BuiltinPatch {
        name: CLASHATDEMONHEAD_JAPAN_BETA,
        game: "Clash at Demonhead",
        rom_name: "Dengeki - Big Bang! (Japan) (Beta)",
        source_crc: 0x0C46_2638,
        // The USA hack built for the Japanese prototype (`clashatdemonheadwide`, `tools/build.py
        // --pack`, -D BETA): the same code shifted in every bank, its RAM the same; the hooks'
        // places found by their code (BETA_PLACES) and the decoder's bank 1 tables its own
        // (`wide_decode/clashatdemonhead.rs`, CLASH_AT_DEMONHEAD_BETA).
        bps: &[],
        pack_file: "clashatdemonhead-japan-beta-widescreen.zxpk",
        options: CLASHATDEMONHEAD_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        // Widescreen fantome: more than 4 KiB of code shown, the extension at $5000-$5FFF.
        zone_data: false,
        idle_loop: Some((0xFF28, 0xFF2B)),
    },
    BuiltinPatch {
        name: MIGHTYFINALFIGHT_USA,
        game: "Mighty Final Fight",
        rom_name: "Mighty Final Fight (USA)",
        source_crc: 0x3F78_037C,
        // A hack pack (`mightyfinalfightwide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/mightyfinalfight.rs`: the section's screens from the stage's map). The
        // game runs its frames in the tasks of a scheduler; its scan finding no task ready jumps
        // back at $FED0: the overclock ends there.
        bps: &[],
        pack_file: "mff-widescreen.zxpk",
        options: MIGHTYFINALFIGHT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFED0, 0xFED2)),
    },
    BuiltinPatch {
        name: MIGHTYFINALFIGHT_EUROPE,
        game: "Mighty Final Fight",
        rom_name: "Mighty Final Fight (Europe)",
        source_crc: 0x7653_103A,
        // The USA hack built for the European build (`mightyfinalfightwide`, PAL): the same code,
        // tables and maps at the same places, the overclock counted in PAL lines.
        bps: &[],
        pack_file: "mff-europe-widescreen.zxpk",
        options: MIGHTYFINALFIGHT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFED0, 0xFED2)),
    },
    BuiltinPatch {
        name: MIGHTYFINALFIGHT_JAPAN,
        game: "Mighty Final Fight",
        rom_name: "Mighty Final Fight (Japan)",
        source_crc: 0x2B16_0BF0,
        // The USA hack built for the Japanese code (`mightyfinalfightwide`, -D JAPAN: the same
        // code and RAM, the play loop and the object drawer 29 bytes lower).
        bps: &[],
        pack_file: "mff-japan-widescreen.zxpk",
        options: MIGHTYFINALFIGHT_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFED0, 0xFED2)),
    },
    BuiltinPatch {
        name: DARKWINGDUCK_USA,
        game: "Darkwing Duck",
        rom_name: "Darkwing Duck (USA)",
        source_crc: 0x5DCE_2EEA,
        // A hack pack (`darkwingduckwide`, `tools/build.py --pack`): the code in the zone
        // fantome, the hooks checked and applied by the core, every per-frame hook in its
        // option's component (the core group holds the reset vector alone). The margins are the
        // margin decoder's (`wide_decode/darkwingduck.rs`: the stage's grid of screens and their
        // layouts). The task scheduler waits for a task to wake at $FE92-$FEA7 (the NMI wakes
        // them, the play loop's task yields at $CADF): the overclock ends at that wait.
        bps: &[],
        pack_file: "darkwingduck-widescreen.zxpk",
        options: DARKWINGDUCK_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xFE92, 0xFEA7)),
    },
    BuiltinPatch {
        name: DARKWINGDUCK_EUROPE,
        game: "Darkwing Duck",
        rom_name: "Darkwing Duck (Europe)",
        source_crc: 0x66F6_A39E,
        // The PAL build: the same code at every place the hack uses (bank 1's boss code, the
        // sound banks and three PAL timings of the fixed bank differ), its own pack of the same
        // sources (`BUILDS`).
        bps: &[],
        pack_file: "darkwingduck-europe-widescreen.zxpk",
        options: DARKWINGDUCK_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xFE92, 0xFEA7)),
    },
    BuiltinPatch {
        name: DARKWINGDUCK_AFTERNOON,
        game: "Darkwing Duck",
        rom_name: "Darkwing Duck (World) (The Disney Afternoon Collection)",
        source_crc: 0xEDC7_E8C6,
        // The Disney Afternoon Collection's build: only bank 2's title text differs from the
        // USA's, its own pack of the same sources (`BUILDS`).
        bps: &[],
        pack_file: "darkwingduck-afternoon-widescreen.zxpk",
        options: DARKWINGDUCK_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xFE92, 0xFEA7)),
    },
    BuiltinPatch {
        name: DARKWINGDUCK_GERMANY,
        game: "Darkwing Duck",
        rom_name: "Darkwing Duck (Germany)",
        source_crc: 0x443F_C6CD,
        // The German PAL build: its text moved the fixed bank's code by $0C from $C5F8 on and
        // bank 5's draw tables; its own pack of the same sources (`BUILDS`, `-D GERMANY`).
        bps: &[],
        pack_file: "darkwingduck-germany-widescreen.zxpk",
        options: DARKWINGDUCK_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xFE92, 0xFEA7)),
    },
    BuiltinPatch {
        name: LITTLESAMSON_USA,
        game: "Little Samson",
        rom_name: "Little Samson (USA)",
        source_crc: 0xB5E3_92E2,
        // A hack pack (`littlesamsonwide`, `tools/build.py --pack`): the code in the zone fantome
        // (timeless: each hook gives back the cycles of the game's code it replaces), the reset
        // and NMI vectors in the core (the game has no IRQ), every option's code a component. The
        // margins are the margin decoder's (`wide_decode/littlesamson.rs`: the stage's screens from
        // the game's world map).
        // The game's logic runs in its main loop, which waits for the NMI at $E701 (LDA $12 / BNE).
        bps: &[],
        pack_file: "littlesamson-widescreen.zxpk",
        options: LITTLESAMSON_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xE701, 0xE704)),
    },
    BuiltinPatch {
        name: LITTLESAMSON_EUROPE,
        game: "Little Samson",
        rom_name: "Little Samson (Europe)",
        source_crc: 0x5B5A_B1F8,
        // The USA hack built for the European ROM (`littlesamsonwide`, `tools/build.py`, PAL, `-D
        // EUROPE`): banks 0-$1D at the USA's places but for two damage places, the fixed bank's code
        // moved (`EUROPE_FIXED`). The decoder is the USA's, its tables 20 bytes further.
        bps: &[],
        pack_file: "littlesamson-europe-widescreen.zxpk",
        options: LITTLESAMSON_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xE715, 0xE718)),
    },
    BuiltinPatch {
        name: LITTLESAMSON_JAPAN,
        game: "Little Samson",
        rom_name: "Seirei Densetsu Lickle (Japan)",
        source_crc: 0x0D34_82D7,
        // The USA hack built for the Japanese ROM (`littlesamsonwide`, `tools/build.py`, `-D JAPAN`):
        // the object banks at the USA's places, the fixed bank's code moved (`JAPAN_FIXED`), three
        // damage places moved. The decoder is the USA's, its tables 6 bytes further.
        bps: &[],
        pack_file: "littlesamson-japan-widescreen.zxpk",
        options: LITTLESAMSON_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: false,
        idle_loop: Some((0xE70A, 0xE70D)),
    },
    BuiltinPatch {
        name: METALSTORM_USA,
        game: "Metal Storm",
        rom_name: "Metal Storm (USA)",
        source_crc: 0xBCAC_BBF4,
        // A hack pack (`metalstormwide`, `tools/build.py --pack`): the code in the zone fantome,
        // the hooks checked and applied by the core. The margins are the margin decoder's
        // (`wide_decode/metalstorm.rs`: the stage's map). The game's logic runs in its NMI; the
        // reset ends in JMP $FCBA, the overclock ends there.
        bps: &[],
        pack_file: "metalstorm-widescreen.zxpk",
        options: METALSTORM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFCBA, 0xFCBD)),
    },
    BuiltinPatch {
        name: METALSTORM_JAPAN,
        game: "Metal Storm",
        rom_name: "Juuryoku Soukou Metal Storm (Japan)",
        source_crc: 0xFDB8_AA9A,
        // The Japanese original's own pack (`BUILDS` of `metalstormwide/tools/build.py`, `-D JAPAN`):
        // the same code and RAM, the NMI and banks 0, 1, 5, 7 and 9 moved by blocks; the same decoder.
        bps: &[],
        pack_file: "metalstorm-japan-widescreen.zxpk",
        options: METALSTORM_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xFCAE, 0xFCB1)),
    },
    // FORMERDAWN_ENTRY_START
    BuiltinPatch {
        name: FORMER_DAWN,
        game: "Former Dawn",
        rom_name: "Former Dawn (demo v3.2, Mesen build)",
        // The Mesen build of the demo (Something Nerdy's MXM-1, mapper 800), NES 2.0 header
        // excluded. A hack pack (`formerdawnwide`, `tools/build.py --pack`): the code in the zone
        // fantome with its data at $3000 (the board keeps $5000-$5FFF), the hooks checked and
        // applied by the core. The margins are the world as the board draws it: each tile's rows
        // from its descriptors, whose windows point into the world in CHR-ROM, those past the
        // two-screen plane from the next screens (`Mxm::captured_background_rows`); none out of
        // the field or in a dialog. Not made: attacks reaching the margins (8-bit collision
        // loops), edge spawns, reserve and slotless: the game makes entities at run time (bank
        // 494 $AAF9 and $B5A1 on deaths, bank 509 $AE90 screen-fixed, bank 492 $B532) but none
        // is a generator nor made from the margins, and none waits for a slot.
        source_crc: 0x6A92_7AE7,
        bps: &[],
        pack_file: "formerdawn-widescreen.zxpk",
        options: FORMER_DAWN_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF77C, 0xF77F)),
    },
    BuiltinPatch {
        name: FORMER_DAWN_N8,
        game: "Former Dawn",
        rom_name: "Former Dawn (demo v3.2, N8 Pro build)",
        // The N8 Pro build of the same demo (its world read from the SD card at each map, into
        // the board's CHR memory): the same pack built with bank 498's places 16 bytes lower and
        // bank 496's damage 4 bytes higher (`tools/build.py`, `-D N8`).
        source_crc: 0x54EF_47AC,
        bps: &[],
        pack_file: "formerdawn-n8-widescreen.zxpk",
        options: FORMER_DAWN_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xF77C, 0xF77F)),
    },
    // FORMERDAWN_ENTRY_END
];

/// Name of the Little Samson (USA) widescreen patch.
pub const LITTLESAMSON_USA: &str = "Little Samson (USA) widescreen";

/// Name of the Little Samson (Europe) widescreen patch.
pub const LITTLESAMSON_EUROPE: &str = "Little Samson (Europe) widescreen";

/// Name of the Seirei Densetsu Lickle (Japan) widescreen patch.
pub const LITTLESAMSON_JAPAN: &str = "Seirei Densetsu Lickle (Japan) widescreen";

const LITTLESAMSON_USA_OPTIONS: &[HackOption] = &[
    // The objects live across the screen's edge in the margins (up to 192 pixels): the scroll, the
    // moves and the scripts carry a page per slot, the stage's list read ahead at the wide edge, the
    // sprites of a margin drawn there; their bit read by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy the list makes at the wide edge waits, its script not run and out of the
    // collisions, until it reaches the place the game makes it at (x $F8, or 8 scrolling left).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: the attacks of the four heroes (slots 0-3: Samson's bells, Kikira's fire, Gamm's
    // punches, K.O.'s bombs) removed and unseen past the screen's edge as in the original. Off:
    // they fly on into the margins and hit the enemies there (16-bit distances).
    HackOption {
        key: "samson_attacks_4_3",
        label: "Attacks limited to 4:3 (all four heroes)",
        label_fr: "Attaques limit\u{e9}es au 4:3 (les quatre h\u{e9}ros)",
        bit: 7,
        default: false,
    },
    // The generators (bank 18 $8073: the walkers and fliers a stage sends at the screen's edge,
    // x $F8 or $08) send them from the wide view's edge instead.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // A margin's spawn leaves two enemy slots free for the game's own, and waits for the game's
    // column when it cannot.
    HackOption {
        key: "margin_reserve",
        label: "Margin enemies leave room for the game's own",
        label_fr: "Les ennemis des marges laissent de la place \u{e0} ceux du jeu",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: a picture drawn by the game's own draw in a slot lent for
    // the draw alone, made by the game's spawn from its list entry where it wakes.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($2F:$2E, its fraction $2D; down too in a stage scrolling down) reported at the play
    // loop's wait ($E30A), its scroll final.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The touch of an enemy or its shot and each hero's hurting tiles take no life; the pits still
    // kill (bank 0E $8594).
    HackOption {
        key: "invincible",
        label: "Invincible (pits still kill)",
        label_fr: "Invincible (les trous tuent toujours)",
        bit: 1,
        default: false,
    },
    // Select in play (where the game would open its heroes' menu) starts the next stage from its
    // beginning, the way the game restarts one after a death; a prologue with its own hero.
    HackOption {
        key: "level_select",
        label: "Level select (Select in play: the next stage)",
        label_fr: "Choix du niveau (Select en jeu : le stage suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Mighty Final Fight (USA) widescreen patch.
pub const MIGHTYFINALFIGHT_USA: &str = "Mighty Final Fight (USA) widescreen";
/// Name of the Mighty Final Fight (Europe) widescreen patch.
pub const MIGHTYFINALFIGHT_EUROPE: &str = "Mighty Final Fight (Europe) widescreen";
/// Name of the Mighty Final Fight (Japan) widescreen patch.
pub const MIGHTYFINALFIGHT_JAPAN: &str = "Mighty Final Fight (Japan) widescreen";

const MIGHTYFINALFIGHT_USA_OPTIONS: &[HackOption] = &[
    // The enemies and objects drawn and alive in the margins (up to 128 pixels): DrawObject's band
    // past the screen widened by the margin ($EA24), their sprites in the margins ($EB6C), the
    // AI's distance to the player kept true past 255 pixels ($F374, $F3A0); the stage's list read
    // ahead by the margin (the pictures or the enemies made ahead, kept in the pack's RAM, never
    // in the game's slots), their sprites on the second sprite page; their bit read by the pack's
    // code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy of the stage's list made ahead in the right margin does nothing until the game's
    // own list reaches it (UpdateEnemies' slot test $800B), then wakes facing the player.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // The generator that sends the gangs in 16 pixels past an edge of the screen while the camera
    // is held ($90C4) sends them 16 pixels past the margin's edge.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generator at the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateur d'ennemis au bord de l'\u{e9}cran large",
        bit: 8,
        default: true,
    },
    // On: an enemy off the 4:3 screen keeps the game's off-screen flag ($0560 bit 7, $EA4D):
    // punches, kicks, throws and the special move miss it, and it hits nothing. Off: an awake enemy
    // drawn in a margin within 256 pixels of the player is hit and hits as on the screen.
    HackOption {
        key: "cody_attacks_4_3",
        label: "Attacks limited to 4:3 (punches, throws, special move)",
        label_fr: "Attaques limit\u{e9}es au 4:3 (coups, projections, attaque sp\u{e9}ciale)",
        bit: 7,
        default: false,
    },
    // An enemy made ahead leaves two enemy slots to the game's own (made only with more free), and
    // an asleep one gives its slot back (a picture again) when fewer are free.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy takes no slot: a picture drawn by the game's own DrawObject in a slot lent
    // for the draw alone; the game makes it at its own column as without the hack.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255), written at the NMI's copy of the scroll
    // ($C029): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($F9:$FC) reported by the play loop after its scroll ($C94E), the picture it
    // makes; a lag frame of the NMI ($C09D) reports no motion.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A hit takes no health and the special move costs none: every
    // health loss of the game ($F925, bank 0 $8776 and $8852 subtract 0); the player is still
    // knocked about.
    HackOption {
        key: "invincible",
        label: "Invincible (no health lost)",
        label_fr: "Invincible (aucun point de vie perdu)",
        bit: 1,
        default: false,
    },
    // Select in play ends the section the game's own way (its exits' action $0E, asked at $C93B
    // and run when the player is free): the next section, after a stage's last the next stage,
    // after the last stage the ending.
    HackOption {
        key: "level_select",
        label: "Level select (Select in play: next section)",
        label_fr: "Choix du niveau (Select en jeu : section suivante)",
        bit: 4,
        default: false,
    },
];

/// Name of the Tecmo Super Bowl (USA) widescreen patch.
pub const TSB_USA: &str = "Tecmo Super Bowl (USA) widescreen";

/// Name of the Tecmo Super Bowl (Japan) widescreen patch.
pub const TSB_JAPAN: &str = "Tecmo Super Bowl (Japan) widescreen";

/// Name of the Tecmo Super Bowl (USA) (Beta) widescreen patch.
pub const TSB_USA_BETA: &str = "Tecmo Super Bowl (USA) (Beta) widescreen";

const TSB_USA_OPTIONS: &[HackOption] = &[
    // The 22 players past the screen (the game keeps them all, it only hides their sprites past
    // the edge, $DB54) drawn in the margins with 16-bit sprite x, with their jump and dive
    // sprite ($DBC6); the sprites' sorting task swaps their high bytes along (bank 23 $90AA);
    // the P1/P2 markers follow their players into the margins, their arrows at the wide edges
    // ($DC0C-$DC6B), the ball, its shadow and a kick's landing marker (bank 23 $9DB6, $9E18). Off:
    // the original screen.
    HackOption {
        key: "margin_enemies",
        label: "Players in the margins",
        label_fr: "Joueurs dans les marges",
        bit: 0,
        default: true,
    },
    // Nearly a frame more of CPU time (overclock 255): the game's tasks finish within the
    // frame, no slowdown.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($55:$54) reported where the field's scroll for the next picture is set
    // ($DCE5; after an injury, bank 20 $A2FE).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The injury check (bank 19 $9E6A, $9E82; season games only) returns at once for a side a
    // person plays (MAN or COA in $75): its players are never injured. There is no life to lose
    // otherwise; tackles end the play by the rules and stay.
    HackOption {
        key: "invincible",
        label: "Invincible (no injury to the players of a side a person plays)",
        label_fr: "Invincible (aucune blessure pour les joueurs d'un camp jou\u{e9} par une personne)",
        bit: 1,
        default: false,
    },
    // The clock task's waits (bank 18 $A269-$A2C7): Select newly pressed in quarters 1-4 sets the
    // clock to 0:01, the quarter ends at its next second the game's own way (after the play under
    // way; the clock stopped, after the next snap).
    HackOption {
        key: "level_select",
        label: "Level select (Select in a game: the clock goes to 0:01, the quarter ends)",
        label_fr: "Choix du niveau (Select en match : l'horloge passe \u{e0} 0:01, le quart-temps finit)",
        bit: 4,
        default: false,
    },
    // The game's own sprite limiter (bank 23, four loops: a ninth sprite in a band of 16 lines
    // hidden, the hidden ones cycled) made unreachable: no flicker.
    HackOption {
        key: "no_flicker",
        label: "No flicker (the game hides no sprite past 8 in a band of 16 lines)",
        label_fr: "Sans clignotement (le jeu ne cache plus de sprite au-del\u{e0} de 8 par bande de 16 lignes)",
        bit: 11,
        default: false,
    },
];

/// Name of the Ninja Gaiden (USA) widescreen patch.
pub const NG_USA: &str = "Ninja Gaiden (USA) widescreen";

/// Name of the Ninja Gaiden (USA) (Beta) widescreen patch.
pub const NG_USA_BETA: &str = "Ninja Gaiden (USA) (Beta) widescreen";

/// Name of the Shadow Warriors (Europe) (Virtual Console) widescreen patch.
pub const NG_EUROPE_VC: &str = "Shadow Warriors (Europe) (Virtual Console) widescreen";

/// Name of the Ninja Ryuuken Den (Japan) widescreen patch.
pub const NG_JAPAN: &str = "Ninja Ryuuken Den (Japan) widescreen";

/// Name of the Ninja Ryuuken Den (Japan) (Wii Virtual Console) widescreen patch.
pub const NG_JAPAN_WII: &str = "Ninja Ryuuken Den (Japan) (Wii Virtual Console) widescreen";

/// Name of the Ninja Gaiden (Japan) (Wii U Virtual Console) widescreen patch.
pub const NG_JAPAN_WIIU: &str = "Ninja Gaiden (Japan) (Wii U Virtual Console) widescreen";

/// Name of the Shadow Warriors (Europe) widescreen patch.
pub const NG_EUROPE: &str = "Shadow Warriors (Europe) widescreen";

/// The options of the Ninja Gaiden packs (every build: the enemies in the margins and the aids).
const NG_USA_OPTIONS: &[HackOption] = &[
    // The enemies keep a 16-bit x (the pack's high byte per slot): they live in [8 - M, 248 + M)
    // (move_x $E05E, the scroll $F28D/$F3BF), the room's list is read ahead by M / 16 columns
    // ($E595), their turns outside the screen translated ($DD54), their sprites drawn in the
    // margins ($F7B3/$F7BD); the lanterns hang ahead and live there too ($D8F2/$D90B). The game
    // has no generators: the entries it makes at the screen's edge behind the camera (the dogs and
    // birds that come from behind) are made at the wide view's edge with this option ($E5E2).
    HackOption {
        key: "margin_enemies",
        label: "Enemies and lanterns in the margins",
        label_fr: "Ennemis et lanternes dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy the list makes ahead in a margin sleeps (its turn skipped, moved by the scroll)
    // until it reaches the screen ($DD54, wide_turn's SLEEP).
    HackOption {
        key: "margin_freeze",
        label: "Enemies made in the margins asleep until they reach the screen",
        label_fr: "Ennemis cr\u{e9}\u{e9}s dans les marges endormis jusqu'\u{e0} l'\u{e9}cran",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: Ryu's thrown weapons lost at the screen's edge and nothing outside the screen hit (the
    // hits' calls $DDF3/$DE02/$DE1D). Off: the weapons fly on in the margins ($D81F) and the
    // sword, spin and weapons hit the enemies there, tested translated.
    HackOption {
        key: "ryu_attacks_4_3",
        label: "Ryu's attacks limited to 4:3",
        label_fr: "Attaques de Ryu limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // A spawn ahead in a margin needs three free slots of the eight (two left for the screen's
    // enemies and the shots), and waits when it cannot; made at the latest where the game makes
    // it ($E595).
    HackOption {
        key: "margin_reserve",
        label: "Room kept for the screen's enemies (the margins leave two slots free)",
        label_fr: "Place gard\u{e9}e pour les ennemis de l'\u{e9}cran (les marges laissent deux cases)",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: a picture kept in the extension's RAM, drawn at its
    // place, the game making the enemy again at its own column (wide_turn's capture).
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // An enemy's or a shot's touch takes no health (hurt_ryu $E1AC); the knockback, the pits and
    // the timer stay.
    HackOption {
        key: "invincible",
        label: "Invincible (no health lost; pits and the timer still kill)",
        label_fr: "Invincible (aucune perte de vie ; les trous et le chrono tuent encore)",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera (stage_x $52:$51, fraction $50) reported at the play loop's wait ($C085).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Paused, Select ends the area the game's own way (finish_area's flag, $C091).
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next area)",
        label_fr: "S\u{e9}lecteur de niveau (pause, puis Select : zone suivante)",
        bit: 4,
        default: false,
    },
];


/// Name of the Bionic Commando (USA) widescreen patch.
pub const BC_USA: &str = "Bionic Commando (USA) widescreen";

const BC_USA_OPTIONS: &[HackOption] = &[
    // The area's objects act, collide and are drawn in the margins: the "on the screen" band
    // ($DF87) widened by the objects' margin, the removal ($DC80) moved out, the sprites placed on
    // 16 bits ($DA0B, $EA33), the collisions' and the aim's x distances on 16 bits.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An object of the area's list in a margin stays as the game keeps one off the screen (its
    // handler not run, out of the collisions) until it reaches the game's band [8, 248).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: the player's shots and arm (slots 1-5) keep the game's band and removal, unseen past the
    // screen's edge. Off: they fly into the margins and hit the enemies there.
    HackOption {
        key: "rad_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // The area generators (bank 3 $AD2C) make their enemies at the screen's edge (x 16, 24, 232,
    // 240): made at the wide view's edge instead; the flyer of type $89 (bank 10 $BF4F) too.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // An enemy in a margin takes a slot only while two of its pool are free; the screen's own
    // objects and the area generators are given a slot kept in a margin past the game's removal.
    HackOption {
        key: "margin_reserve",
        label: "Slots kept for the screen's enemies",
        label_fr: "Cases gard\u{e9}es pour les ennemis de l'\u{e9}cran",
        bit: 9,
        default: true,
    },
    // Nearly a frame more of CPU time (overclock 255, the main loop's frame start $C129): no lag
    // frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($B6:$B7 across, $B9:$BA down) reported at the main loop's end ($C145), in an
    // area's play only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Each loss of life ($0779) made a read: an enemy's touch or shot ($E7D7), the hurt costing
    // two more (bank 13 $AE72), the map's top-down fights (bank 13 $9138), the touch that kills
    // at once ($F03C) and the countdown's time-out (bank 14 $BF02). Falling off the area's bottom
    // still kills.
    HackOption {
        key: "invincible",
        label: "Invincible (falls still kill)",
        label_fr: "Invincible (les chutes tuent toujours)",
        bit: 1,
        default: false,
    },
    // Select on the map (bank 13 $A493, the helicopter at a node) takes it to the next area,
    // Left + Select to the previous one; the game's own arrival and descent follow.
    HackOption {
        key: "level_select",
        label: "Level select (map: Select next area, Left+Select previous)",
        label_fr: "Choix du niveau (carte : Select zone suivante, Gauche+Select pr\u{e9}c\u{e9}dente)",
        bit: 4,
        default: false,
    },
];

/// Name of the Bionic Commando (Europe) widescreen patch.
pub const BC_EUROPE: &str = "Bionic Commando (Europe) widescreen";

/// Name of the Hitler no Fukkatsu: Top Secret (Japan) widescreen patch.
pub const BC_JAPAN: &str = "Hitler no Fukkatsu - Top Secret (Japan) widescreen";

/// Name of the TMNT II: The Arcade Game (USA) widescreen patch.
pub const TMNT2_USA: &str = "TMNT II: The Arcade Game (USA) widescreen";

/// Name of the TMNT II: The Arcade Game (Europe) widescreen patch.
pub const TMNT2_EUROPE: &str = "TMNT II: The Arcade Game (Europe) widescreen";

/// Name of the TMNT II: The Arcade Game (Australia) widescreen patch.
pub const TMNT2_AUSTRALIA: &str = "TMNT II: The Arcade Game (Australia) widescreen";

/// Name of the Teenage Mutant Ninja Turtles (Japan) widescreen patch, the TMNT II hack.
pub const TMNT2_JAPAN: &str = "Teenage Mutant Ninja Turtles (Japan) widescreen";

const TMNT2_USA_OPTIONS: &[HackOption] = &[
    // The objects past an edge (the game's flag $0556) drawn in the margins (up to 200 pixels),
    // their removal band moved out ($F3DD/$F3E6), the stage list's foot soldiers made past the
    // wide view's edge (bank 9 $A9C6) and its world objects past the right edge made ahead, as
    // soon as their place is in the margin ($D2F5); their bit read by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A world object made ahead sleeps ($F0F1: its script not run, moved by the scroll) until
    // its trigger, where the game makes it, or until it reaches the screen.
    HackOption {
        key: "margin_freeze",
        label: "Objects made ahead asleep in the margins",
        label_fr: "Objets cr\u{e9}\u{e9}s en avance endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep objects in grey",
        label_fr: "Objets endormis en gris",
        bit: 6,
        default: false,
    },
    // On: the objects that hurt the enemies (slots 4-6, $E827) removed at the original's band,
    // unseen past the edge. Off: drawn in the margins, hitting nothing past an edge.
    HackOption {
        key: "turtle_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // The generators' foot soldiers (kind $23, bank 10 $815A) sent from the wide view's edge,
    // within the stage's ends.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // A soldier sent from the wide edge leaves an enemy slot pair free for the game's own (its
    // shots, items, the next soldiers); when it cannot, it comes from the game's own edge.
    HackOption {
        key: "margin_reserve",
        label: "Margin enemies keep a slot free (else they come from the screen's edge)",
        label_fr: "Les ennemis des marges laissent une place libre (sinon ils arrivent du bord de l'\u{e9}cran)",
        bit: 9,
        default: true,
    },
    // An object made ahead and asleep is a picture instead (frame, palette, place kept, drawn
    // in a lent slot), its slot free; the game makes it itself at its trigger.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep objects take no slot (pictures until they wake)",
        label_fr: "Objets endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // The players' health ($0568, $056A) refilled at each NMI ($FE6C).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($B4:$B1, fraction $AE) reported at the NMI's end ($FE75).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Paused in play, Select ends the stage as its last enemy beaten does (the NMI's hook).
    HackOption {
        key: "level_select",
        label: "Level select (paused, Select: next stage)",
        label_fr: "S\u{e9}lecteur de niveau (en pause, Select : niveau suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Kid Icarus (USA, Europe) widescreen patch.
pub const KI_USA: &str = "Kid Icarus (USA, Europe) widescreen";

const KI_USA_OPTIONS: &[HackOption] = &[
    // The pack's code (wide_late, at the NMIs' last call $C856) with an objects' margin: nothing in
    // a vertical stage's margins (black, owner's choice of 2026-12-30); world 2's
    // items and moving platforms made ahead in the right margin from the game's two lists, the
    // objects leaving left drawn on, the sprites across the screen's edges in the margins. Off: the
    // original screen's objects only.
    HackOption {
        key: "margin_enemies",
        label: "Enemies and items in the margins",
        label_fr: "Ennemis et objets dans les marges",
        bit: 0,
        default: true,
    },
    // World 2's list objects made ahead in the right margin wait still (the platforms' handler
    // $A9A4 not run) until the camera brings them where the game makes them; the sky world's
    // waves coming from the wide edges are pictures until the game makes them.
    HackOption {
        key: "margin_freeze",
        label: "Objects ahead asleep in the margins",
        label_fr: "Objets en avance endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep objects in grey",
        label_fr: "Objets endormis en gris",
        bit: 6,
        default: false,
    },
    // World 2's platforms made ahead in the margins hold one of the slots $60-$90 only while the
    // game keeps one of the other three busy, and give it back (a picture again) as soon as the
    // other three free, so that the game's wave of four ($9F54) is never held back. Off, a margin
    // platform keeps its slot until the game makes it.
    HackOption {
        key: "margin_reserve",
        label: "Margin platforms give their slots back to the game's waves",
        label_fr: "Les plateformes des marges rendent leurs cases aux vagues du jeu",
        bit: 9,
        default: true,
    },
    // An asleep platform takes no slot: a picture drawn by the game's own drawing in a slot lent for
    // the draw alone, made by the game's list where it wakes.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep objects take no slot (pictures until they wake)",
        label_fr: "Objets endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // The enemies born at the screen's edges come from the wide view's edges, reaching the
    // screen's where and when the game makes them: in the sky world (bank 3: kinds $30 and $40 on
    // a timer, $A090; $38 by the scroll, $A455) and in world 2 (bank 2 $A78A: the kind $48 born at
    // x $F7 on the floor found by $E053, held until the camera brings its 16-bit x there, its
    // floor read in the screen ahead the pack decodes as the game's $AE60 does). Pictures while
    // margin_freeze is on, made at once and awake otherwise. Off, born at the screen's edges as
    // the game. The vertical stages and the fortresses have none (their enemies are made in place
    // by the rows and the rooms).
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemies born at the edges come from the wide edges",
        label_fr: "Les ennemis n\u{e9}s aux bords arrivent des bords larges",
        bit: 8,
        default: true,
    },
    // On, Pit's arrows end at the screen's edge as the game ends them ($D675); off, in the sky
    // world and in world 2 they fly on into the margins on 16-bit x's, hit the enemies there and,
    // in world 2, stop on the margin's walls (the tile test $E035 read at the true position).
    HackOption {
        key: "pit_attacks_4_3",
        label: "Pit's arrows limited to 4:3",
        label_fr: "Fl\u{e8}ches de Pit limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // The damage of a touch or a shot (bank 7 $DB2E), of the hurting tiles ($CFA3) and the sky
    // world's (bank 3 $B149) becomes 0; falls still end a life.
    HackOption {
        key: "invincible",
        label: "Invincible (falls still end a life)",
        label_fr: "Invincible (les chutes co\u{fb}tent toujours une vie)",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera reported by each stage loop's stirring (banks 2, 3, 5): a vertical stage's y ($1A
    // screen x 240 + $FD line, checked frame by frame in 1-1), world 2's and the sky world's x
    // ($1B - 1, $FE); none in a fortress. The core smooths the motion across only today.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Paused in a stage or a fortress, Select clears it as its end does (bit 7 of $AB); in the sky
    // world, first the flight on to Medusa ($C9 = $32).
    HackOption {
        key: "level_select",
        label: "Level select (paused, Select: next stage)",
        label_fr: "S\u{e9}lecteur de niveau (en pause, Select : niveau suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Kid Icarus (USA, Europe) (Rev 1) widescreen patch.
pub const KI_REV1: &str = "Kid Icarus (USA, Europe) (Rev 1) widescreen";

/// Name of the Kid Icarus (USA, Europe) (Rev 1) (Virtual Console) widescreen patch.
pub const KI_REV1_VC: &str = "Kid Icarus (USA, Europe) (Rev 1) (Virtual Console) widescreen";

/// Name of the `StarTropics` (USA) widescreen patch.
pub const STARTROPICS_USA: &str = "StarTropics (USA) widescreen";

/// Name of the `StarTropics` (USA) (Virtual Console) widescreen patch.
pub const STARTROPICS_USA_VC: &str = "StarTropics (USA) (Virtual Console) widescreen";

/// Name of the `StarTropics` (Europe) widescreen patch.
pub const STARTROPICS_EUROPE: &str = "StarTropics (Europe) widescreen";

/// Name of the `StarTropics` (Europe) (Virtual Console) widescreen patch.
pub const STARTROPICS_EUROPE_VC: &str = "StarTropics (Europe) (Virtual Console) widescreen";

const STARTROPICS_USA_OPTIONS: &[HackOption] = &[
    // On the map, the people (and the parked Sub-C) taken as near Mike within the margins too
    // (MapObjects_NearPlayerX, bank 29 $AB7C) and drawn there with their 16-bit x ($B09F); in a
    // dungeon's wide room, the enemies of the other half the game holds off the screen drawn in
    // the margins (EnemySprites_UpdateFlags $B8AE, EnemySprites_Build $B8DC, the multiplexer's
    // OAM places after SpriteMux_Run). Their bit is read by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "People and enemies in the margins",
        label_fr: "Personnages et ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A person the game would hold still off the screen (past $80 / $87 pixels of Mike) is drawn
    // in the margin but neither wanders nor blocks ($AC49, $ADD1) until the game's own band takes
    // it; a dungeon's margin enemy is held as the game holds it off the screen (no chase, shot nor
    // contact) until the screen takes it or a shot of Mike's reaches it. Off, both act in the
    // margins: the enemies are on the screen for the game with a ninth bit of x in every compare
    // with Mike, his weapon and the shots (bank 24 AI, bank 25 Combat, bank 27 projectiles).
    HackOption {
        key: "margin_freeze",
        label: "Asleep in the margins (people and enemies wait until the original screen reaches them)",
        label_fr: "Endormis dans les marges (personnages et ennemis attendent que l'\u{e9}cran d'origine les atteigne)",
        bit: 5,
        default: false,
    },
    // The asleep people's and enemies' sprites drawn in grey (`$3101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep people and enemies in grey",
        label_fr: "Personnages et ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames. Off, no lines: the hack's
    // work adds no lag frame (measured).
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera of the next picture reported at the NMI's logic done (bank 30 $818D): on the map
    // Mike's position less 128 pixels both ways, in a dungeon the next scroll's x unrolled.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Hud_Playing's damage (bank 26 $A163) becomes 0; a fatal fall (PendingDamage bit 7) still
    // kills.
    HackOption {
        key: "invincible",
        label: "Invincible (fatal falls still kill)",
        label_fr: "Invincible (les chutes mortelles tuent toujours)",
        bit: 1,
        default: false,
    },
    // The game's own debug start (bank 30 $8001 set): at power-on, Select+Start opens the
    // chapter select and Start the dungeon select; a game begun there is never saved. Its other
    // debug tests are kept off: Start walking through walls (bank 29 $A190), Select held making a
    // dungeon left by its entrance finished and saved (bank 31 $E411), Select alone starting the
    // ending (bank 31 $E140, to the title instead). A game begun from the title saves as usual.
    HackOption {
        key: "level_select",
        label: "Level select (at power-on: Select+Start chapters, Start dungeons; those games are not saved)",
        label_fr: "Choix du niveau (\u{e0} l'allumage : Select+Start chapitres, Start donjons ; ces parties ne sont pas sauvegard\u{e9}es)",
        bit: 4,
        default: false,
    },
    // On: Mike's shots are removed at the 4:3 screen's edge as in the original (bank 26 $AFBD).
    // Off, in a wide room, they fly on into the margins (within the room) with a ninth bit of x,
    // hit the enemies there (16-bit Combat_CheckWeapon1/2) and wake an asleep one they reach.
    HackOption {
        key: "mike_attacks_4_3",
        label: "Mike's shots limited to the 4:3 screen",
        label_fr: "Tirs de Mike limit\u{e9}s \u{e0} l'\u{e9}cran 4:3",
        bit: 7,
        default: false,
    },
];

/// Name of the Life Force (USA) widescreen patch.
pub const LF_USA: &str = "Life Force (USA) widescreen";
/// Name of the Life Force (USA) (Rev 1) widescreen patch.
pub const LF_REV1: &str = "Life Force (USA) (Rev 1) widescreen";
/// Name of the Life Force - Salamander (Europe) (Virtual Console) widescreen patch.
pub const LF_EUROPE_VC: &str = "Life Force - Salamander (Europe) (Virtual Console) widescreen";
/// Name of the Life Force - Salamander (Europe) widescreen patch.
pub const LF_EUROPE: &str = "Life Force - Salamander (Europe) widescreen";
/// Name of the Salamander (Japan) widescreen patch.
pub const SAL_JAPAN: &str = "Salamander (Japan) widescreen";

const LF_USA_OPTIONS: &[HackOption] = &[
    // The enemies keep a 9-bit x by slot (the pack's high byte, tracked from each run's move):
    // made ahead from the stage's list read ahead by the objects' margin (up to 240 pixels,
    // horizontal stages), going on into the margins past the screen's edges (both orientations),
    // drawn there, removed past the wide band; in a margin they touch nothing.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A spawn of the list made ahead in the right margin runs its first state, then waits, its
    // handler not run, moving with the terrain, out of the collisions, until it reaches x 240,
    // where the game makes it.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // A generator (the list's kind 3, sending its enemies at x 240, $DCDA) on the screen sends them
    // at the wide view's right edge, at most 3 at once on their way in, 4 slots left free.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // On: the ship's shots removed at the screen's edge as the original's. Off: they fly on into
    // the right margin and hit the enemies there (the shots' test of a pair in the same margin).
    HackOption {
        key: "vic_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // A margin's spawn leaves two slots free for the game's own (else it waits, a record, made at
    // the latest where the game makes it); a game's spawn finding no slot takes back a margin's.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back after its first state: a picture drawn by the game's own
    // builder, made again by the game's spawn where it wakes.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera reported at the NMI's end ($E7C5), in play: a horizontal stage's x ($44:$43,
    // fraction $42), a vertical one's y (from $44 and $43, its fraction from $42).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy's touch passed as during the game's own invincibility after a new ship ($D1A9), the
    // terrain's touch passed ($C3E2).
    HackOption {
        key: "invincible",
        label: "Invincible (enemies and walls harmless)",
        label_fr: "Invincible (ennemis et murs inoffensifs)",
        bit: 1,
        default: false,
    },
    // Select in the pause ends the stage the game's own way ($4E, as a boss's death).
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next stage)",
        label_fr: "Choix du niveau (pause, puis Select : niveau suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Ice Hockey (USA) widescreen patch.
pub const ICEHOCKEY_USA: &str = "Ice Hockey (USA) widescreen";

const ICEHOCKEY_USA_OPTIONS: &[HackOption] = &[
    // The skaters, both goalies and the puck drawn in the margins (their world x less the
    // camera, 16 bits), and the teams' flags on the rink's board; the bit read by the pack's
    // code. Every player always exists and acts on the whole rink: only the drawing changes.
    HackOption {
        key: "margin_enemies",
        label: "Players and puck in the margins",
        label_fr: "Joueurs et palet dans les marges",
        bit: 0,
        default: true,
    },
    // The knock-downs ($B21A, $B221: checks, the goalies' bumps, hard shots) skipped for the
    // skaters of a team a pad plays; fights and penalties are the game's.
    HackOption {
        key: "invincible",
        label: "Invincible (your skaters never knocked down)",
        label_fr: "Invincible (vos joueurs jamais renvers\u{e9}s)",
        bit: 1,
        default: false,
    },
    // Select in play puts the period clock at 0:00 ($CEB1): the game's own end of the period, the
    // next one or the match's end.
    HackOption {
        key: "level_select",
        label: "Level select (Select in play ends the period)",
        label_fr: "Choix du niveau (Select en jeu finit la p\u{e9}riode)",
        bit: 4,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The rink's scroll ($FD) reported at the NMI's last call ($8108).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
];

/// Name of the Maniac Mansion (USA) widescreen patch.
pub const MANIACMANSION_USA: &str = "Maniac Mansion (USA) widescreen";
/// Name of the Maniac Mansion (USA) (Beta) widescreen patch.
pub const MANIACMANSION_USA_BETA: &str = "Maniac Mansion (USA) (Beta) widescreen";
/// Names of the European builds' Maniac Mansion widescreen patches.
pub const MANIACMANSION_EUROPE: &str = "Maniac Mansion (Europe) widescreen";
/// See [`MANIACMANSION_EUROPE`].
pub const MANIACMANSION_FRANCE: &str = "Maniac Mansion (France) widescreen";
/// See [`MANIACMANSION_EUROPE`].
pub const MANIACMANSION_GERMANY: &str = "Maniac Mansion (Germany) widescreen";
/// See [`MANIACMANSION_EUROPE`].
pub const MANIACMANSION_ITALY: &str = "Maniac Mansion (Italy) widescreen";
/// See [`MANIACMANSION_EUROPE`].
pub const MANIACMANSION_SPAIN: &str = "Maniac Mansion (Spain) widescreen";
/// See [`MANIACMANSION_EUROPE`].
pub const MANIACMANSION_SWEDEN: &str = "Maniac Mansion (Sweden) widescreen";

/// A European build of Maniac Mansion (PAL; English, French, German, Italian, Spanish, Swedish):
/// a later version of the engine, the same RAM, its code moved; a pack each, built by
/// `maniacmansionwide/tools/build.py` from the build's places. The main loop's wait for its next
/// tick, scaled for 50 Hz ($C2E9-$C2FD).
const fn maniacmansion_europe(
    name: &'static str,
    rom_name: &'static str,
    source_crc: u32,
    pack_file: &'static str,
) -> BuiltinPatch {
    BuiltinPatch {
        name,
        game: "Maniac Mansion",
        rom_name,
        source_crc,
        bps: &[],
        pack_file,
        options: MANIACMANSION_USA_OPTIONS,
        after_other_way_state: None,
        advanced: false,
        boot_window: None,
        boot_window_keeps_prg_ram: false,
        boot_zone: true,
        zone_data: true,
        idle_loop: Some((0xC2E9, 0xC2FE)),
    }
}

const MANIACMANSION_USA_OPTIONS: &[HackOption] = &[
    // The room's characters (the kids, the Edisons, the tentacles...) drawn in the margins: the
    // actors' visibility test (bank 0 $97DE), their screen x ($F377) and each sprite's x
    // ($ED2F) widened to 16 bits: the pack's component of this key (off: the game's own code),
    // its bit also read by the code. Every actor of the room has its slot from the room's entry
    // and acts off the screen: only the drawing changes.
    HackOption {
        key: "margin_enemies",
        label: "Characters in the margins",
        label_fr: "Personnages dans les marges",
        bit: 0,
        default: true,
    },
    // The script opcode putActorInRoom ($CFD4) puts no kid (actors 1-7) in the dungeon (room 4):
    // the Edisons' capture. The puzzles' deaths are the game's.
    HackOption {
        key: "invincible",
        label: "Invincible (no kid locked in the dungeon; the puzzles' deaths remain)",
        label_fr: "Invincible (aucun enfant enferm\u{e9} au cachot ; les morts des \u{e9}nigmes restent)",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, the NMI's $E37F): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The playfield's scroll ($07) reported after the NMI's split ($E3E0) and again where the main
    // loop stores a new one ($E4B5, STA $07), the picture the next frame shows; in a room.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // In the pause menu, Select moves the kid played to the next room of the house (Left +
    // Select the previous one), loaded on "Back to the Mansion" ($F7B1, the keys' read).
    HackOption {
        key: "level_select",
        label: "Room select (pause, Select: next room, Left + Select: previous; then Back to the Mansion)",
        label_fr: "Choix de la pi\u{e8}ce (pause, Select : pi\u{e8}ce suivante, Gauche + Select : pr\u{e9}c\u{e9}dente ; puis Back to the Mansion)",
        bit: 4,
        default: false,
    },
];

/// Name of the Teenage Mutant Ninja Turtles III (USA) widescreen patch.
pub const TMNT3_USA: &str = "Teenage Mutant Ninja Turtles III (USA) widescreen";

/// Name of the Teenage Mutant Ninja Turtles 2 (Japan) widescreen patch.
pub const TMNT3_JAPAN: &str = "Teenage Mutant Ninja Turtles 2 (Japan) widescreen";

const TMNT3_USA_OPTIONS: &[HackOption] = &[
    // The enemies off the screen (their 16-bit x relative to the screen) drawn in the margins (up
    // to 224 pixels): the list of the objects to draw ($973A), their place and sprites on 16 bits
    // ($9369, $93CF, $96A7, $970B); the stage's objects from kind $C0 kept within the wide view
    // when the scroll leaves them (bank 11 $CF15). The pack's code reads the bit.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The waves of the stage's scripts make their enemies at x -1 or 257 (bank 1 $DC2E), or on the
    // page left or right ($DBB9): made at the wide view's edge instead, they walk in through the
    // margin.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy waves start at the widescreen edge",
        label_fr: "Vagues d'ennemis au bord du widescreen",
        bit: 8,
        default: true,
    },
    // The stage's list read ahead (bank 0 $A001, the call $839B): the objects it places past the
    // right edge shown in the margin while the camera is short of their entry, asleep (their
    // routine not run, bank 1 $D9B9; out of the collisions); the game makes them at its own camera
    // (an asleep object's slot taken again at $A0A6). The scan stops at a lock.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins (the stage's list read ahead)",
        label_fr: "Ennemis fig\u{e9}s dans les marges (liste de la sc\u{e8}ne lue en avance)",
        bit: 5,
        default: false,
    },
    // The asleep enemies (and their pictures) drawn in grey.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis fig\u{e9}s en gris",
        bit: 6,
        default: false,
    },
    // Asleep objects (margin_freeze_slotless off) made only with two enemy slots free (an asleep
    // object always gives its slot back when the game finds none: $A32A, $A0A6, $D35E).
    HackOption {
        key: "margin_reserve",
        label: "The margins' enemies never take the last free slot",
        label_fr: "Les ennemis des marges ne prennent jamais la derni\u{e8}re case libre",
        bit: 9,
        default: true,
    },
    // With margin_freeze, the asleep enemies are pictures, not objects: each entry waiting in a
    // margin is drawn there, still, as the last picture of its kind in this stage; the game makes
    // it at its own camera, in its own slot.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until their entry)",
        label_fr: "Ennemis fig\u{e9}s sans case (images jusqu'\u{e0} leur entr\u{e9}e)",
        bit: 10,
        default: false,
    },
    // On: an enemy a turtle threw stops being a missile as it leaves the screen (bank 1 $DAAD) and
    // hits only enemies on the screen (bank 14 $A8C7), as the original. Off: it flies on into the
    // margin and knocks down the enemies there.
    HackOption {
        key: "turtle_attacks_4_3",
        label: "Thrown enemies stop at 4:3",
        label_fr: "Ennemis lanc\u{e9}s arr\u{ea}t\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
    // The stores of a player's health after a hit ($04F1,X: bank 6 $A449 and $AA44, bank 7 $D214
    // and $D861, the game's death test after them reading the kept health) and its drains while
    // held (bank 6 $AD0C, $B22E) skipped; a fall off the bottom of the playfield (bank 7 $D826)
    // still kills.
    HackOption {
        key: "invincible",
        label: "Invincible (falls still kill)",
        label_fr: "Invincible (les chutes tuent toujours)",
        bit: 1,
        default: false,
    },
    // Select while paused ($FE22) ends the stage the way a boss's defeat does ($40 = $0F): the
    // turtle walks off, the stage's clear, the next stage.
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next stage)",
        label_fr: "S\u{e9}lecteur de niveau (pause, puis Select : sc\u{e8}ne suivante)",
        bit: 4,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($7B, high byte $FF bit 0; down $7E x 240 + $7D) reported at the NMI's last call
    // ($F856), its logic done, in play only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
];

/// Name of the Blades of Steel (USA) widescreen patch.
pub const BLADESOFSTEEL_USA: &str = "Blades of Steel (USA) widescreen";
/// Name of the Blades of Steel (USA) (Virtual Console) widescreen patch.
pub const BLADESOFSTEEL_USA_VC: &str = "Blades of Steel (USA) (Virtual Console) widescreen";
/// Name of the Blades of Steel (Europe) widescreen patch.
pub const BLADESOFSTEEL_EUROPE: &str = "Blades of Steel (Europe) widescreen";
/// Name of the Blades of Steel (Europe) (Virtual Console) widescreen patch.
pub const BLADESOFSTEEL_EUROPE_VC: &str = "Blades of Steel (Europe) (Virtual Console) widescreen";

const BLADESOFSTEEL_USA_OPTIONS: &[HackOption] = &[
    // The skaters and the puck drawn in the margins (their x on 16 bits, the game's own
    // metasprites): a component of the pack applied with the option on (the culls $E0AF and
    // $E736, the sprite build's end $802A), so that with it off no code runs in a frame.
    HackOption {
        key: "margin_enemies",
        label: "Skaters and puck in the margins",
        label_fr: "Joueurs et palet dans les marges",
        bit: 0,
        default: true,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera across ($41:$40) and down ($42) reported at the NMI's last call ($C25A), its
    // logic done, in a game only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A fight's punches of team 1 (the computer, or pad 2) not counted (bank 0 $AECC): pad 1's
    // skater loses no fight.
    HackOption {
        key: "invincible",
        label: "Invincible (never loses a fight)",
        label_fr: "Invincible (ne perd aucune bagarre)",
        bit: 1,
        default: false,
    },
    // Select in play ends the period the game's own way (the clock at 0:00, $CF91).
    HackOption {
        key: "level_select",
        label: "Level select (Select in play ends the period)",
        label_fr: "Choix du niveau (Select en jeu finit la p\u{e9}riode)",
        bit: 4,
        default: false,
    },
];

/// Name of the Super Dodge Ball (USA) widescreen patch.
pub const SUPERDODGEBALL_USA: &str = "Super Dodge Ball (USA) widescreen";

/// Name of the Super Dodge Ball (USA) (Virtual Console) widescreen patch.
pub const SUPERDODGEBALL_USA_VC: &str = "Super Dodge Ball (USA) (Virtual Console) widescreen";

/// Name of the Nekketsu Koukou Dodgeball-bu (Japan) widescreen patch.
pub const SUPERDODGEBALL_JAPAN: &str = "Nekketsu Koukou Dodgeball-bu (Japan) widescreen";

/// Name of the Nekketsu Koukou Dodgeball-bu (Japan) (Virtual Console) widescreen patch.
pub const SUPERDODGEBALL_JAPAN_VC: &str =
    "Nekketsu Koukou Dodgeball-bu (Japan) (Virtual Console) widescreen";

const SUPERDODGEBALL_USA_OPTIONS: &[HackOption] = &[
    // The game's off-screen freeze ($E3F7, 160 pixels from the screen's centre) moved out by the
    // objects' margin and the sprite build's clips ($8485, $8307 bank 5) opened to the margins:
    // the twelve players acted and drawn there. Its hooks (and the wrap's) are a component of the
    // option: with it off no hook costs a cycle in the game's logic.
    HackOption {
        key: "margin_enemies",
        label: "Players in the margins",
        label_fr: "Joueurs dans les marges",
        bit: 0,
        default: true,
    },
    // A player past the game's band (160 from the centre) stays frozen as the game freezes him
    // ($C05D, his update skipped) and is drawn still; he wakes where the game wakes him.
    HackOption {
        key: "margin_freeze",
        label: "Players asleep past the original view (the game's own freeze)",
        label_fr: "Joueurs endormis hors de la vue d'origine (le gel du jeu)",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep players in grey",
        label_fr: "Joueurs endormis en gris",
        bit: 6,
        default: false,
    },
    // On: a player knocked across the screen by the shots of kinds 8 and 11 comes back at the
    // screen's other edge ($9AC3 bank 1), as the original's. Off: at the wide view's edges.
    HackOption {
        key: "sam_attacks_4_3",
        label: "Knocked players wrap at the 4:3 edges",
        label_fr: "Joueurs projet\u{e9}s renvoy\u{e9}s aux bords du 4:3",
        bit: 7,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The playfield's scroll ($FD, $EC bit 0) reported where the frame's start loads it from the
    // camera ($F12E) and before every phase's wait for sprite 0 ($F13A), in a match.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The hit's damage (bank 3 $966D) keeps the life of the player's team (bit 7 of $7A/$7B):
    // every hit, every shot.
    HackOption {
        key: "invincible",
        label: "Invincible (your team loses no life)",
        label_fr: "Invincible (votre \u{e9}quipe ne perd pas de vie)",
        bit: 1,
        default: false,
    },
    // In a World Cup match, paused, Select empties the other team ($80/$81): the game ends the
    // match won its own way ($C17D) and goes to the next one.
    HackOption {
        key: "level_select",
        label: "Match select (pause, then Select: the match won)",
        label_fr: "Choix du match (pause, puis Select : match gagn\u{e9})",
        bit: 4,
        default: false,
    },
    // Nothing blinks: the sprite build takes no back player out of the sort list on even frames
    // (bank 5 $80A1, JSR $8125; with the margins the copy's `wide_flicker` reads the bit), the
    // pictures having no 8-sprites-per-line limit; the CPU team's active player is no longer
    // hidden on odd frames ($C12E-$C149, the game's only marker of him, given up at the owner's
    // request) and the "1" over the player's is drawn on every frame ($C126).
    HackOption {
        key: "no_flicker",
        label: "No flicker",
        label_fr: "Sans clignotement",
        bit: 11,
        default: false,
    },
];

/// Name of the Gremlins 2: The New Batch (USA) widescreen patch.
pub const GREMLINS2_USA: &str = "Gremlins 2: The New Batch (USA) widescreen";

/// Name of the Gremlins 2: The New Batch (Europe) widescreen patch.
pub const GREMLINS2_EUROPE: &str = "Gremlins 2: The New Batch (Europe) widescreen";

/// Name of the Gremlins 2: The New Batch (Europe) (Beta) widescreen patch.
pub const GREMLINS2_EUROPE_BETA: &str = "Gremlins 2: The New Batch (Europe) (Beta) widescreen";

/// Name of the Gremlin 2: Shinshu Tanjou (Japan) widescreen patch.
pub const GREMLINS2_JAPAN: &str = "Gremlin 2: Shinshu Tanjou (Japan) widescreen";

/// Name of the Gremlins 2: The New Batch (USA) (Beta) widescreen patch.
pub const GREMLINS2_USA_BETA: &str = "Gremlins 2: The New Batch (USA) (Beta) widescreen";

const GREMLINS2_USA_OPTIONS: &[HackOption] = &[
    // The stage list's entries of the margins' columns made, moving and drawn there (up to 160
    // pixels each side; the pack's component margin_enemies).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An entry made in a margin sleeps (its handler not run, drawn still at its spawn state)
    // until the game's own spawn makes that entry, which then starts where the copy stood.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: Gizmo's shots removed at the screen's edge as in the original (bank 10 $9CA5). Off:
    // the game removes them there as the original does, the hack keeps a ghost of each that flies
    // on into the margins, drawn there, its code run held, and the pairs the original lacks
    // (ghosts, the margins' awake enemies) are tested in zone time after the game's hit test.
    HackOption {
        key: "gizmo_attacks_4_3",
        label: "Gizmo's shots limited to 4:3",
        label_fr: "Tirs de Gizmo limit\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
    // A margin's spawn leaves two of the list's ten slots free for the game's own spawns, and waits
    // (tried again each frame) when it cannot; the game makes it at its own column at the latest.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: a record (its entry, its place, its kept picture) drawn
    // each frame, made again by the game's spawn from its entry where it wakes.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The scroll the next picture is drawn at ($C6:$FD across, $C9 x 240 + $FC down) and the
    // render camera's fractions, reported at the main loop's wait ($C83C), in play only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The two DEC $AD that take a heart (a hit's knock-back's end, a fall's end) made LDA $AD.
    HackOption {
        key: "invincible",
        label: "Invincible (hits and falls cost no heart)",
        label_fr: "Invincible (coups et chutes sans perte de c\u{153}ur)",
        bit: 1,
        default: false,
    },
    // Select in play ends the stage the game's way (the state a boss's end sets, $CD = $82).
    HackOption {
        key: "level_select",
        label: "Level select (Select in play: next stage)",
        label_fr: "Choix du niveau (Select en jeu : stage suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Dragon Warrior II (USA) widescreen patch.
pub const DRAGONWARRIOR2_USA: &str = "Dragon Warrior II (USA) widescreen";

/// Name of the Dragon Quest II (Japan) widescreen patch.
pub const DRAGONQUEST2_JAPAN: &str = "Dragon Quest II (Japan) widescreen";

const DRAGONWARRIOR2_USA_OPTIONS: &[HackOption] = &[
    // The people of the towns, castles and shrines (the maps' only moving things: the fights are
    // random, on their own screen) drawn in the margins on the extension's second sprite page,
    // from their place and picture (the people loop's x test $DB41 widened, its drawing $DB91),
    // the game's own sprite groups and logic untouched.
    HackOption {
        key: "margin_enemies",
        label: "People in the margins",
        label_fr: "Habitants dans les marges",
        bit: 0,
        default: true,
    },
    // The game moves every person of the map wherever it is: off (the game's own rule), the
    // people of the margins walk; on, a person past the game's band (the people loop's drawing
    // tests) keeps its place and its step until it comes into the band (the moves' loop $D924,
    // read with the people's margin). A scripted walk ($38 bit 7) and a person on a set path
    // (motion $20) always move, so that the cutscenes end.
    HackOption {
        key: "margin_freeze",
        label: "People of the margins still",
        label_fr: "Habitants des marges immobiles",
        bit: 5,
        default: false,
    },
    // The still people of the margins drawn grey (the second page's asleep flag).
    HackOption {
        key: "margin_freeze_tint",
        label: "Still people in grey",
        label_fr: "Habitants immobiles en gris",
        bit: 6,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, the NMI's sound bank switch $C0C6): far
    // fewer lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The player's place less the screen's offset ($2A:$2B, $2C:$2D) reported at the wait for the
    // NMI ($C1DC), the frame's work done: x and y in pixels.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // No hit point lost by a party member: the battles' damage (bank 4 $AF31), an enemy's Defeat
    // or Sacrifice (bank 4 $AD63), the member's own Sacrifice (bank 4 $A394), the field's loss
    // (bank 6 $A1C7: the poison's steps, the swamps, the damage floors).
    HackOption {
        key: "invincible",
        label: "Invincible (no hit points lost, no instant death)",
        label_fr: "Invincible (aucun point de vie perdu, pas de mort instantan\u{e9}e)",
        bit: 1,
        default: false,
    },
    // In the field, Select newly pressed: the next of the 7 save points through the game's own
    // Return (bank 6 $BF3A: refused in the dungeons, the towers and some castles); the game's save
    // point and story flags unchanged.
    HackOption {
        key: "level_select",
        label: "Level select (in the field, Select: the next save point, by the Return spell)",
        label_fr: "S\u{e9}lecteur de niveau (sur le terrain, Select : le point de sauvegarde suivant, par le sort Retour)",
        bit: 4,
        default: false,
    },
];

/// Name of the Gargoyle's Quest II (USA) widescreen patch.
pub const GARGOYLESQUEST2_USA: &str = "Gargoyle's Quest II (USA) widescreen";

/// Name of the Gargoyle's Quest II (Europe) widescreen patch.
pub const GARGOYLESQUEST2_EUROPE: &str = "Gargoyle's Quest II (Europe) widescreen";

/// Name of the Red Arremer II (Japan) widescreen patch.
pub const REDARREMER2_JAPAN: &str = "Red Arremer II (Japan) widescreen";

const GARGOYLESQUEST2_USA_OPTIONS: &[HackOption] = &[
    // The map's enemies (and the people of the towns) made, moving and drawn in the margins: the
    // pack's component margin_enemies (the spawn list's view, the sprite build's screen and band
    // widened, three x tests made 16-bit); off, its hooks are not applied. Its code runs in the
    // zone's hold, each hook giving back the game's cycles it replaces, so the game lags as without it.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy made in a margin waits, its handler not run and out of the collisions, until it
    // comes into the 4:3 view, where the game makes its enemies.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: Firebrand's shots (slots 1-3) removed as they leave the 4:3 screen, as the game's, and an
    // enemy off that screen not hit. Off: they fly on in the margins and hit the enemies there.
    HackOption {
        key: "firebrand_attacks_4_3",
        label: "Firebrand's shots limited to 4:3",
        label_fr: "Tirs de Firebrand limit\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
    // A margin's spawn leaves two enemy slots free for the game's own and waits when it cannot;
    // the game's own spawn takes an asleep enemy's slot when none is free.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy takes no slot: a picture drawn by the game's own draw in a slot lent for
    // the draw alone, made by the game's spawn when it comes into the 4:3 view.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($F9:$FC across, $FB x 240 + $FA down) reported at the play loop's wait for
    // the frame ($E479), its camera final; the playfield's bottom (192) in the side views.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The touch of enemies and their shots and the hurting floors knock Firebrand back without
    // costing life; the floors of instant death too (made hurting ones, $E408).
    HackOption {
        key: "invincible",
        label: "Invincible (hits and deadly floors only knock back)",
        label_fr: "Invincible (coups et sols mortels : recul seulement)",
        bit: 1,
        default: false,
    },
    // Select in play runs the game's own dead debug code ($E49D): the next map from its start
    // (Left held: the previous one).
    HackOption {
        key: "level_select",
        label: "Level select (Select in play: next map, Left + Select: previous)",
        label_fr: "Choix du niveau (Select en jeu : carte suivante, Gauche + Select : pr\u{e9}c\u{e9}dente)",
        bit: 4,
        default: false,
    },
];

/// Name of the G.I. Joe (USA) widescreen patch.
pub const GIJOE_USA: &str = "G.I. Joe (USA) widescreen";

const GIJOE_USA_OPTIONS: &[HackOption] = &[
    // The area's enemies made, moving and drawn in the margins (up to 208 pixels): the lists' read-ahead
    // and the removal band out by the margin, the sprites past the screen on the second sprite page.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An entry made in a margin (out of the game's span, the camera less 32 to plus 288) waits, its
    // handler not run, until its place reaches that span; an object the game keeps still off the
    // screen ($E7BE) stays still in the margins too, drawn.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // The kind $39 fliers, which the game starts at the screen's right edge (bank 7 $AA71), start at the
    // wide view's right edge instead.
    HackOption {
        key: "margin_edge_spawns",
        label: "Fliers come in at the widescreen edge",
        label_fr: "Les volants arrivent au bord du widescreen",
        bit: 8,
        default: true,
    },
    // A margin's entry is made only while more than four object slots are free; otherwise it waits,
    // made at the latest where the game makes it.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // With the sleep, a margin's entry takes no slot: a picture of it until its place reaches the
    // game's span, where the game makes it.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($CC:$CB, $CE:$CD) reported at the play loop's wait for the NMI (bank $0C $807A).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The game's own debug flag of its damage routine ($E40E) on, and the auto-scrolling stages'
    // deaths at the screen's edge ($ABE2) off; pits still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits and the clock still kill)",
        label_fr: "Invincible (les trous et le chrono tuent toujours)",
        bit: 1,
        default: false,
    },
    // Up held and Select pressed in play ends the stage as the game's debug code does ($BF = $21).
    HackOption {
        key: "level_select",
        label: "Level select (hold Up, press Select in play: next stage)",
        label_fr: "Choix du niveau (Haut tenu, Select en jeu : stage suivant)",
        bit: 4,
        default: false,
    },
    // On, the player's shots stay the original's, unseen past the 4:3 edge; off, they fly into
    // the margins (a ninth bit for their x) and hit the awake enemies there, their bit read by
    // the pack's code.
    HackOption {
        key: "player_attacks_4_3",
        label: "Player's shots limited to 4:3",
        label_fr: "Tirs du joueur limit\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
];
// end GIJOE_USA_OPTIONS

/// Name of the Adventure Island II (USA) widescreen patch.
pub const ADVENTUREISLAND2_USA: &str = "Adventure Island II (USA) widescreen";

const ADVENTUREISLAND2_USA_OPTIONS: &[HackOption] = &[
    // The stage's enemies made, moving and drawn in the margins (up to 160 pixels), their bit read
    // by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy made in a margin waits, its script not run, until it reaches the place the game
    // makes its enemies at (x below 320, or -32 and up scrolling left).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // The one object the game makes at the screen's edge (riding the mount $40) made at the wide
    // view's edge instead.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // On: Higgins' axes unseen past the screen's edge and removed at the original's band. Off: drawn
    // in the margins, they hit the enemies there.
    HackOption {
        key: "higgins_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // A margin's spawn leaves two enemy slots free for the game's own, and waits when it cannot;
    // made at the latest where the game makes it.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: a picture drawn by the game's own draw in a slot lent
    // for the draw alone, made again by the game's spawn where it wakes.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($B3:$B2) reported at the NMI's last call ($E142), its logic done.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Enemies, their shots, the hurting tiles and rocks harmless, the energy not draining; pits and
    // water still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits still kill)",
        label_fr: "Invincible (les trous tuent toujours)",
        bit: 1,
        default: false,
    },
    // Select in a stage of the islands' maps ends it the game's own way (walk off, bonus, stage
    // cleared on the map); bosses and special rooms are played.
    HackOption {
        key: "level_select",
        label: "Level select (Select in play clears the stage)",
        label_fr: "Choix du niveau (Select en jeu finit le stage)",
        bit: 4,
        default: false,
    },
];
/// Name of the Darkwing Duck (USA) widescreen patch.
pub const DARKWINGDUCK_USA: &str = "Darkwing Duck (USA) widescreen";
/// Name of the Darkwing Duck (Europe) widescreen patch.
pub const DARKWINGDUCK_EUROPE: &str = "Darkwing Duck (Europe) widescreen";
/// Name of the Darkwing Duck (World) (The Disney Afternoon Collection) widescreen patch.
pub const DARKWINGDUCK_AFTERNOON: &str =
    "Darkwing Duck (World) (The Disney Afternoon Collection) widescreen";
/// Name of the Darkwing Duck (Germany) widescreen patch.
pub const DARKWINGDUCK_GERMANY: &str = "Darkwing Duck (Germany) widescreen";

const DARKWINGDUCK_USA_OPTIONS: &[HackOption] = &[
    // The component margin_enemies: the stage list's scan widened to the margins (bank 4 $80DE,
    // within the section the camera can scroll through), the objects alive to 16 pixels past
    // the wide view and drawn there on the extension's second sprite page (the draw's place
    // test bank 5 $8042 / bank 4 $9842, its sprite loop $81AB / $999C), never shown for the
    // game's collisions there; the distances across ($F928, $F95C) and the walkers' edges
    // (bank 6) in 16 bits. Up to 248 pixels.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An entry made in a margin is passed over by the objects' loops (bank 6 $8008, bank 1
    // $8808, wide_think) until it reaches the screen or is hit.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies' sprites flagged grey on the second page.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: Darkwing's gas (slots 2-4) removed 16 pixels past the screen as in the original. Off:
    // it flies into the margins and hits the enemies there ($FAAE's shown tests, $FB0F's
    // distance in 16 bits).
    HackOption {
        key: "darkwing_attacks_4_3",
        label: "Darkwing's gas limited to 4:3",
        label_fr: "Gaz de Darkwing limit\u{e9} au 4:3",
        bit: 7,
        default: false,
    },
    // A margin's spawn leaves two enemy slots free for the screen's (bank 4 $8126, wide_slot);
    // a spawn that waits is tried again each frame, last at the original's place.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // With margin_freeze: an entry of a margin is a picture of the reserve, no slot taken, until
    // the game makes it at its own place (wide_slot, wide_pictures at $CAB8 / $CACE).
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, the play loop's $CA59): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($FD:$FC across, $FB x 240 + $FA down) reported at the play loop's frame end
    // ($CADB).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The hurt routine $F9C2 returns at once: no heart lost to a touch, a shot or a hurting
    // tile; a fall off the screen still kills.
    HackOption {
        key: "invincible",
        label: "Invincible (pits still kill)",
        label_fr: "Invincible (les trous tuent toujours)",
        bit: 1,
        default: false,
    },
    // In the pause, Select clears the stage the game's own way (Darkwing's state $11, the boss's
    // capture's end): the scene, the stage counted, back to the map.
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: stage cleared)",
        label_fr: "Choix du niveau (pause, puis Select : niveau termin\u{e9})",
        bit: 4,
        default: false,
    },
];


/// Name of the Clash at Demonhead (USA) widescreen patch.
pub const CLASHATDEMONHEAD_USA: &str = "Clash at Demonhead (USA) widescreen";
/// Name of the Dengeki - Big Bang! (Japan) widescreen patch.
pub const CLASHATDEMONHEAD_JAPAN: &str = "Dengeki - Big Bang! (Japan) widescreen";
/// Name of the Dengeki - Big Bang! (Japan) (Beta) widescreen patch.
pub const CLASHATDEMONHEAD_JAPAN_BETA: &str = "Dengeki - Big Bang! (Japan) (Beta) widescreen";

const CLASHATDEMONHEAD_USA_OPTIONS: &[HackOption] = &[
    // The objects of the margins drawn on the second sprite page from their world place: the game's
    // own hidden ones (b7 of $0350,X clear, $F6F9's off-screen bands) and the area list's entries
    // whose column is in a margin (bank 4's list, scanned after the sprite 0 split, bank 6 $B9B8);
    // the frame's settings at the NMI ($FF06). The hack's code runs with the machine held, each
    // hook giving back the game's cycles it stands in for: the frames end as the original's. Off
    // or margin 0: the original game.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The list's entries of the margins stay asleep until their column reaches the screen, where the
    // game makes them (pictures, or objects whose handler is skipped, bank 5 $8083). Off: the hack
    // makes them at once and every object of the margins acts as on the screen: its handler runs
    // at its place in the objects' loop, held, shown inside the screen, its distance to the
    // player, what it makes and its terrain from its true place (src/wide.s run_inloop); the original's hidden path of it
    // runs first on the game's time when the original keeps it, and the objects only the margins
    // keep are held through the loop and the sprites' build.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins (until their column reaches the screen)",
        label_fr: "Ennemis endormis dans les marges (jusqu'\u{e0} ce que leur colonne atteigne l'\u{e9}cran)",
        bit: 5,
        default: false,
    },
    // The asleep pictures and objects of the margins drawn in grey.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // Before the game makes an entry at its own column (bank 4 $82D3, $8301), the objects only the
    // margins keep leave (those made ahead, and those past the original's far band): the game's limits
    // per kind (fewer than 3 or 4 objects, bank 4 $8449, $843F) see the original's objects.
    HackOption {
        key: "margin_reserve",
        label: "Next enemies on time (the margins' objects leave when the game makes its own)",
        label_fr: "Ennemis suivants \u{e0} l'heure (ceux des marges partent quand le jeu fait les siens)",
        bit: 9,
        default: true,
    },
    // Asleep enemies take no slot: the list's entries of the margins are pictures only, and an object
    // past the far band ($F79A) leaves its picture there; the game's objects are its own.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until the game makes them)",
        label_fr: "Les ennemis endormis ne prennent pas de place (images jusqu'\u{e0} ce que le jeu les fasse)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, the NMI's $FF09): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera of the next picture reported at the play loop's end (bank 6 $B9D1).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The energy's loss ($C4F9, every hit and hurting place) takes the game's own no-damage path, and
    // the kind that empties it at once (bank 5 $907F) leaves it.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // On, Bang's shots are removed at the screen's edge as in the game; off, the weapons' edge
    // tests (bank 6 $897B, $8B8E, $8CA6, $8DCB, $907A, $9082) see the wide view's: the shots fly
    // into the margins, drawn there, stopped by their walls ($88E5), hitting the margins' awake
    // enemies (src/wide.s page 1). The game makes no enemy at the screen's edge (its list, fixed
    // places, parents): no generators to push.
    HackOption {
        key: "bang_attacks_4_3",
        label: "Bang's attacks limited to 4:3",
        label_fr: "Attaques de Bang limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // On the game's own route map (bank 2), at a new game and at each route's end: Select or Up the
    // next route, Down the one before, Left/Right ten (42 routes); the game enters the one shown.
    HackOption {
        key: "level_select",
        label: "Level select (on the route map: Select or Up/Down, Left/Right ten)",
        label_fr: "Choix du niveau (sur la carte : Select ou Haut/Bas, Gauche/Droite dix)",
        bit: 4,
        default: false,
    },
];
/// Name of the Vice: Project Doom (USA) widescreen patch.
pub const VICE_USA: &str = "Vice - Project Doom (USA) widescreen";

/// Name of the Gun-Dec (Japan) widescreen patch.
pub const VICE_JAPAN: &str = "Gun-Dec (Japan) widescreen";

/// The options of the Vice: Project Doom pack. No `margin_edge_spawns`: every enemy comes from the
/// stage's list (made when its column is drawn, $FE05) or from another object (its shots, bank 12
/// $8ABE); no code makes an object at the screen's edge.
const VICE_USA_OPTIONS: &[HackOption] = &[
    // The objects' band moved out by the margin ($F28E), the list's entries made at the wide
    // view's edge columns ($EF02, a sweep at an area's start and after a jump), each once (an
    // entry the edge made is not made again at the game's column, $FEB3), their sprites drawn in
    // the margins on the second sprite page (bank 10 $80B2, $80C3, $81D9), an object in the wide
    // view hurting from afar as on the screen ($F3A8), the children an object throws kept in the
    // margins (bank 12 $8ABE). The game has no generators (every enemy is a list entry with its
    // own slot; no code reads the camera to place one), so there are no edge spawns to move. The
    // driving stages' road is the screen's width ($D3F7): no margins there. Off or margin 0: the
    // original.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The enemies' contact, the hurting tiles and the crushing tested as during the hit's blink
    // ($FA53, $D24C, $DD28), the life's one subtraction made 0 for any other hit ($FCD6: shots,
    // the driving stages' cars) and the time's count kept at 1 ($FD7F). The pits still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits still kill; the time stops at 1)",
        label_fr: "Invincible (les trous tuent toujours ; le temps s'arr\u{ea}te \u{e0} 1)",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, at the NMI's counts $E5C1): no slowdown.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($0C:$0B across, $0D down) reported before the main loop's wait for the NMI
    // ($E427), in the side-scrolling and driving stages.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Select newly pressed in a scene (the title, the story between the stages) opens the game's
    // own debug stage menu (mode $0D, $E4C2/$E4D2): Up and Down choose the stage, A starts it.
    HackOption {
        key: "level_select",
        label: "Level select (Select on the title or a story scene: Up/Down, then A)",
        label_fr: "Choix du niveau (Select sur le titre ou une sc\u{e8}ne : Haut/Bas, puis A)",
        bit: 4,
        default: false,
    },
    // An entry the wide edge makes runs its first frame (its picture), then waits, its script and
    // its moves not run ($F20D, $F21D), until the game's own column makes it (its original
    // moment, even if it shows on the screen before) or it is hit.
    HackOption {
        key: "margin_freeze",
        label: "Enemies ahead in the margins wait asleep",
        label_fr: "Les ennemis en avance dans les marges attendent endormis",
        bit: 5,
        default: false,
    },
    // The asleep enemies' sprites greyed (the second page's flag).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies greyed",
        label_fr: "Ennemis endormis gris\u{e9}s",
        bit: 6,
        default: false,
    },
    // Quinn's shots, grenades and whip (slots 1-3) removed at the original's band and drawn only
    // on the 4:3 screen ($F28E, the sprite tests). Off: they fly on into the margins and hit the
    // enemies there.
    HackOption {
        key: "quinn_attacks_4_3",
        label: "Quinn's attacks limited to 4:3",
        label_fr: "Attaques de Quinn limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // An entry the wide edge reaches while its slot is in use (each entry has its own slot), or
    // whose slot the game's own entry takes back, waits as a record and is made as soon as its slot
    // is free and its place still off the screen; the game's own column makes it otherwise. The
    // game's own entry always finds its slot as in the original: an object the band keeps there
    // past the original's band (or kept once past it) is removed for it ($FEB3).
    HackOption {
        key: "margin_reserve",
        label: "Enemies of the margins wait for their slot (reserve)",
        label_fr: "Les ennemis des marges attendent leur emplacement (r\u{e9}serve)",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: its picture is kept and drawn at its place ($EBF4), the
    // enemy made again in its slot at the game's own column. Past 64 sprites on the second page the
    // pictures left out turn each frame.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures)",
        label_fr: "Les ennemis endormis ne prennent pas d'emplacement (images)",
        bit: 10,
        default: false,
    },
];


/// Name of the Super C (USA) widescreen patch.
pub const SUPERC_USA: &str = "Super C (USA) widescreen";

/// Name of the Super C (World) (Contra Anniversary Collection) widescreen patch.
pub const SUPERC_WORLD: &str = "Super C (World) (Contra Anniversary Collection) widescreen";

/// Name of the Super C (World) (Konami Collector's Series) widescreen patch.
pub const SUPERC_WORLD_KCS: &str = "Super C (World) (Konami Collector's Series) widescreen";

/// Name of the Probotector II (Europe) widescreen patch.
pub const PROBOTECTOR2_EUROPE: &str = "Probotector II (Europe) widescreen";

/// Name of the Probotector II (World) widescreen patch.
pub const PROBOTECTOR2_WORLD: &str = "Probotector II (World) widescreen";

/// Name of the Super Contra (Japan) widescreen patch.
pub const SUPERCONTRA_JAPAN: &str = "Super Contra (Japan) widescreen";

const SUPERC_USA_OPTIONS: &[HackOption] = &[
    // The horizontal levels' enemies (1, 3, 4, 8) made, moving and drawn in the margins, up to 128
    // pixels: the level's list read ahead by the margin (bank 4 $9150), the 16-bit x, the removal
    // past the wide view (bank 3 $A6C0, $A702). Its bit read by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy the list makes in the right margin runs its first frame, then waits, moved by the
    // scroll only and out of every touch, until it reaches the original screen (wide_enemy).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: the players' shots removed at the original's edges (bank 0 $9227). Off: they fly on into
    // the margins and hit the enemies there, the touch tested with 16-bit distances.
    HackOption {
        key: "superc_attacks_4_3",
        label: "The players' shots limited to 4:3",
        label_fr: "Tirs des joueurs limit\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
    // The soldier generator (bank 0 enemy_gen_routine) sends its soldiers from the wide view's
    // edges, the ground found there (bank 0 $95BF, $958E, $9517).
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // A margin's enemy leaves two of the 14 slots free for the game's own: when the slots run
    // short it waits as a picture in the hack's records, made again by the game's spawn when three
    // slots are free or when it reaches the original screen (off: the list's entry waits at its
    // column).
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back once its first frame ran: its picture and its list entry
    // kept in the hack's records, made again by the game's spawn where it wakes.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($63:$FD across, $82 x 240 + $FC down) reported after the NMI's logic ($FBBF).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // kill_player_x ($F6AC) returns at once: an enemy's touch and its bullets kill no more, as the
    // Probotector build's own testing flag does. Pits and crushing walls still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits and crushing walls still kill)",
        label_fr: "Invincible (les trous et les murs qui \u{e9}crasent tuent toujours)",
        bit: 1,
        default: false,
    },
    // The game's own hidden AREA menu (game_routine_02's @level_select, the Japanese build's)
    // after the title: Up or Down picks the level, Start plays it.
    HackOption {
        key: "level_select",
        label: "Level select (the game's hidden AREA menu after the title: Up/Down, then Start)",
        label_fr: "Choix du niveau (le menu AREA cach\u{e9} du jeu apr\u{e8}s le titre : Haut/Bas, puis Start)",
        bit: 4,
        default: false,
    },
];

/// Name of the Bucky O'Hare (USA) widescreen patch.
pub const BUCKYOHARE_USA: &str = "Bucky O'Hare (USA) widescreen";
/// Name of the Bucky O'Hare (Europe) widescreen patch.
pub const BUCKYOHARE_EUROPE: &str = "Bucky O'Hare (Europe) widescreen";
/// Name of the Bucky O'Hare (Japan) widescreen patch.
pub const BUCKYOHARE_JAPAN: &str = "Bucky O'Hare (Japan) widescreen";

const BUCKYOHARE_USA_OPTIONS: &[HackOption] = &[
    // Component `margin_enemies` (every hook of the margins, none applied with it off): each slot's
    // ninth bit, the list read ahead at the wide edges, the scripts seen at the screen's edge, the
    // terrain of the true column, the collisions and the sprites on 16 bits. None in the vertical
    // areas and the escape pod's ride.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The entries made ahead wait asleep (no script, no hit) until they come on the screen.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // The crew's shots go at the screen's edge, as in the original; off, they fly through the
    // band, wake the sleepers they reach and give their slot back when a new shot needs it.
    HackOption {
        key: "bucky_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // The floating logs (Enemy19, bank 2 $891F) start at the band's edge.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // An object in a margin whose slot the game's read gives to a new entry is kept still,
    // and put back, every byte, once its slot is free.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // With margin_freeze, an entry read ahead is a picture taking no slot until the game's own
    // read makes it.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot",
        label_fr: "Ennemis endormis sans case",
        bit: 10,
        default: false,
    },
    // Component `no_slowdown`: the NMI's call of UpdateSound ($FBC3) asks for the overclock.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // Component `smooth_scroll`: after UpdateLevelScroll ($C3EF), the camera from game RAM.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Component `invincible`: the damage's test of the player's life (bank 0 $8519) and the
    // deadly floors (bank 0 $92A6, made solid); the pits still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits still kill)",
        label_fr: "Invincible (les trous tuent toujours)",
        bit: 1,
        default: false,
    },
    // Component `level_select`: the paused frame ($C3E7); Select goes to the next area.
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next area)",
        label_fr: "Choix du niveau (pause, puis Select : zone suivante)",
        bit: 4,
        default: false,
    },
];
/// Name of The Goonies II (USA) widescreen patch.
pub const GOONIES2_USA: &str = "The Goonies II (USA) widescreen";

/// Name of The Goonies II (Europe) widescreen patch.
pub const GOONIES2_EUROPE: &str = "The Goonies II (Europe) widescreen";

/// Name of the Goonies 2 (Japan) widescreen patch.
pub const GOONIES2_JAPAN: &str = "Goonies 2 (Japan) widescreen";

const GOONIES2_USA_OPTIONS: &[HackOption] = &[
    // The area's enemies and things made, moving and drawn in the margins (up to 88 pixels): list
    // A's window, list B's read-ahead and list C's window moved out, the removal band past the
    // wide view, the sprites' high bytes. The pack's component of that name: every widescreen
    // hook, so that off the game is the original.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy the hack makes in a margin runs its first frame, then waits (its handler and
    // animation not run, touching nothing) until its list entry reaches the place the game makes
    // it, or it is hit (`wide_ai`).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies (and their pictures) drawn in grey.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: Mikey's slingshot stones and bombs removed at the screen's edges, an enemy off the
    // screen untouchable, as in the original. Off: they fly on into the margins and hit the enemies
    // there (16-bit distances, `wide_shot`, `wide_hitgate`, `wide_hitdx`).
    HackOption {
        key: "mikey_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // The swooping enemy (type 7) waits past the wide view's right edge instead of 32 pixels past
    // the screen's (`wide_edge7`).
    HackOption {
        key: "margin_edge_spawns",
        label: "Swooping enemies wait past the widescreen edge",
        label_fr: "Ennemis plongeurs en attente au-del\u{e0} du bord du widescreen",
        bit: 8,
        default: true,
    },
    // A margin's entry of list A waits while an entry of the game's window waits for its slot; an
    // asleep margin's enemy gives its slot back to an entry the game makes; list B's entries
    // refused for their slot at the wide edge are tried again up to the game's edge.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: a picture drawn by the game's own object draw in the
    // spare sprites, made again where the game makes its entry.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, the NMI's last call $C0BC): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The scroll the next NMI writes ($12, $10 bit 0) and the camera's fraction $2E, reported at
    // the play loop's copy of the camera ($E01B), in the side view only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Enemies, their touch and the hurting places harmless, a bomb's blast too (bank 0 $B175, bank 6
    // $9225: the energy's loss made 0); the hurt still knocks Mikey back, a fall into a pit still
    // loses the life.
    HackOption {
        key: "invincible",
        label: "Invincible (pits still kill)",
        label_fr: "Invincible (les trous tuent toujours)",
        bit: 1,
        default: false,
    },
    // In the side view, Right or Left held and Select pressed: the next or previous area of the
    // world, entered at its first restart point the way the game restarts an area ($E3C0).
    HackOption {
        key: "level_select",
        label: "Level select (hold Right / Left, press Select: next / previous area)",
        label_fr: "Choix du niveau (Droite / Gauche tenu, Select : zone suivante / pr\u{e9}c\u{e9}dente)",
        bit: 4,
        default: false,
    },
];
/// Name of the Little Nemo: The Dream Master (USA) widescreen patch.
pub const LITTLENEMO_USA: &str = "Little Nemo: The Dream Master (USA) widescreen";

/// Name of the Little Nemo: The Dream Master (Europe) widescreen patch.
pub const LITTLENEMO_EUROPE: &str = "Little Nemo: The Dream Master (Europe) widescreen";

/// Name of the Pajama Hero Nemo (Japan) widescreen patch.
pub const LITTLENEMO_JAPAN: &str = "Pajama Hero Nemo (Japan) widescreen";

const LITTLENEMO_USA_OPTIONS: &[HackOption] = &[
    // The area's enemies made, moving and drawn in the margins (up to 160 pixels): the list's scan
    // ($D34A, four screens), its window, the pop-in tests and the removal band ($D5B9) moved out,
    // the sprites' x of the build (bank 10 $812E), the margins' sprites on the second sprite page:
    // a component of the pack (its code runs only with the option on), the options below read
    // their bits in it.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy the list makes in a margin waits, its handler not run ($D599), touching neither
    // Nemo nor his candy and shots, until it reaches the place the game makes its enemies at (32
    // pixels past the screen's edges; on the screen for the kinds the game makes only there).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: Nemo's candy and scepter shots (slots 14 and 15) unseen past the screen's edge and
    // removed at the original's band. Off: drawn in the margins, they hit the enemies there.
    HackOption {
        key: "nemo_attacks_4_3",
        label: "Nemo's candy and shots limited to 4:3",
        label_fr: "Bonbons et tirs de Nemo limit\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
    // The objects the enemies' handlers make at the screen's edge (banks 5 and 6: at the camera
    // plus 256, or at a random edge) made past the wide view's edge instead.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // A margin's spawn (kept in its slot or as a record) leaves two enemy slots free for the
    // game's own and never takes the CHR bank the game's enemies of another kind need ($D8FB and
    // the six kinds' own slot loops): it waits, made at the latest where the game makes it.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: a record of its slot's bytes, drawn by the game's own
    // draw on a slot lent for the draw alone, put back in a slot where it wakes.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($55:$56 across, $58:$59 down, their fractions) reported at the scheduler's end
    // of the frame ($FC2F), every task done.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy's touch or its shot no longer costs life ($E0BE, the game's own skip while Nemo
    // blinks); pits, spikes and the scrolling's squeeze ($D66A) still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits, spikes and the scrolling's squeeze still kill)",
        label_fr: "Invincible (les trous, les pics et l\u{2019}\u{e9}crasement du d\u{e9}filement tuent toujours)",
        bit: 1,
        default: false,
    },
    // Select on the title opens the game's own hidden dream select ($CA1E, which its code Up,
    // Select, Left, Right, A, A, B opens): A picks the next dream, Start begins it.
    HackOption {
        key: "level_select",
        label: "Level select (Select on the title: A picks the dream, Start)",
        label_fr: "Choix du niveau (Select sur le titre : A choisit le r\u{ea}ve, Start)",
        bit: 4,
        default: false,
    },
];

/// Name of the Double Dragon (USA) widescreen patch.
pub const DOUBLEDRAGON_USA: &str = "Double Dragon (USA) widescreen";

/// Name of the Double Dragon - Sou Setsu Ryuu (Japan) widescreen patch (the USA's pack).
pub const DOUBLEDRAGON_JAPAN: &str = "Double Dragon - Sou Setsu Ryuu (Japan) widescreen";

/// Name of the Double Dragon (Europe) widescreen patch (PAL).
pub const DOUBLEDRAGON_EUROPE: &str = "Double Dragon (Europe) widescreen";

/// Name of the Double Dragon (Europe) (Virtual Console) widescreen patch.
pub const DOUBLEDRAGON_EUROPE_VC: &str = "Double Dragon (Europe) (Virtual Console) widescreen";

/// Name of the Double Dragon - Sou Setsu Ryuu (Japan) (Beta) widescreen patch.
pub const DOUBLEDRAGON_JAPAN_BETA: &str = "Double Dragon - Sou Setsu Ryuu (Japan) (Beta) widescreen";

const DOUBLEDRAGON_USA_OPTIONS: &[HackOption] = &[
    // The game's objects, kept on 16-bit x's and off the screen by the game, drawn in the margins
    // (the sprites' x at $FA1F), removed past the margin instead of 64 pixels past the screen (bank 6
    // $8C1D), the weapons in flight past the margin too ($DE00); their bit read by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A section's enemy waiting for its trigger (bank 6 $86A4: its screen x below its threshold,
    // $8863, or the band test, $8C1D) keeps the game's trigger: it stands asleep in the margin until
    // the original wakes it. Off: the triggers move out by the objects' margin.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins (until the original wakes them)",
        label_fr: "Ennemis endormis dans les marges (jusqu'au r\u{e9}veil de l'original)",
        bit: 5,
        default: false,
    },
    // The sprites of a waiting enemy in a margin greyed ($FA1F).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: a knife Billy throws is removed at the screen's edge, as in the original ($DE00; the other
    // weapons fly past it in the original). Off: it flies on into the margins and hits the enemies there.
    HackOption {
        key: "billy_attacks_4_3",
        label: "Billy's thrown knives stop at the 4:3 edge",
        label_fr: "Les couteaux lanc\u{e9}s par Billy s'arr\u{ea}tent au bord du 4:3",
        bit: 7,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, the play NMI's $E104): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera of the next picture kept at the main loop's scroll ($E5F3) and reported at its wait
    // for the NMI ($E651).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The hits' damage to a player none (bank 4 $AA6F, bank 6 $B5B1); the falls still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (falls still kill)",
        label_fr: "Invincible (les chutes tuent toujours)",
        bit: 1,
        default: false,
    },
    // Right on the mode menu moves the starting mission on (1 to 4), Left back ($E2C9); a new game
    // starts there (the players' records written at $E32F).
    HackOption {
        key: "level_select",
        label: "Level select (Right on the mode menu: next starting mission)",
        label_fr: "Choix du niveau (Droite sur le menu des modes : mission de d\u{e9}part suivante)",
        bit: 4,
        default: false,
    },
    // While the section's list has enemies to come ($041E), an enemy leaves at the original's band
    // (bank 6 $8C1D, its removal): its slot frees when the original frees it and the list's next
    // enemy comes at the original's moment ($91EC). Off: it lives on in the margins.
    HackOption {
        key: "margin_reserve",
        label: "Next enemies on time (margin enemies leave while more are to come)",
        label_fr: "Ennemis suivants \u{e0} l'heure (ceux des marges partent tant que d'autres doivent venir)",
        bit: 9,
        default: true,
    },
];

/// The Japanese prototype's options: the USA's but `billy_attacks_4_3`, its knives having no removal
/// at the screen's edges to keep (their branch at $DDD4 goes to an RTS).
const DOUBLEDRAGON_BETA_OPTIONS: &[HackOption] = &[
    DOUBLEDRAGON_USA_OPTIONS[0],
    DOUBLEDRAGON_USA_OPTIONS[1],
    DOUBLEDRAGON_USA_OPTIONS[2],
    DOUBLEDRAGON_USA_OPTIONS[4],
    DOUBLEDRAGON_USA_OPTIONS[5],
    DOUBLEDRAGON_USA_OPTIONS[6],
    DOUBLEDRAGON_USA_OPTIONS[7],
    DOUBLEDRAGON_USA_OPTIONS[8],
];

/// Name of the Gauntlet (USA) widescreen patch.
pub const GAUNTLET_USA: &str = "Gauntlet (USA) widescreen";
/// Name of the Gauntlet (USA) (Unl) widescreen patch.
pub const GAUNTLET_USA_UNL: &str = "Gauntlet (USA) (Unl) widescreen";

const GAUNTLET_USA_OPTIONS: &[HackOption] = &[
    // The object scan widened to the margins (bank 1 $990D, the component margin_enemies): the
    // monsters, generators and sprite-drawn objects (Death, acid, the Hydra) there run, their
    // sprites and the monsters' shots drawn there; up to 128 pixels, the whole room.
    HackOption {
        key: "margin_enemies",
        label: "Monsters in the margins",
        label_fr: "Monstres dans les marges",
        bit: 0,
        default: true,
    },
    // A monster or generator in a margin is not run (wide_move $9980, wide_generator $996A): it
    // waits, drawn, until the game's own 15 columns scan it, as the original leaves them off its
    // screen.
    HackOption {
        key: "margin_freeze",
        label: "Monsters asleep in the margins",
        label_fr: "Monstres endormis dans les marges",
        bit: 5,
        default: false,
    },
    // The extension's grey is for sprites: the sprite-drawn ones asleep (Death, acid, the
    // Hydra's heads); the monsters are tiles of the maze and keep their colours.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep Death, acid and Hydra in grey (tile monsters keep their colours)",
        label_fr: "Mort, acide et Hydre endormis en gris (les monstres en tuiles gardent leurs couleurs)",
        bit: 6,
        default: false,
    },
    // On: the heroes' shots removed at the original's band, the screen ($B0FB). Off: they fly
    // into the margins and hit what is there.
    HackOption {
        key: "hero_attacks_4_3",
        label: "Heroes' shots limited to 4:3",
        label_fr: "Tirs des h\u{e9}ros limit\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
    // An awake margin generator (margin_freeze off) makes a monster only while 12 object slots
    // stay free for the screen's (wide_generator $996A).
    HackOption {
        key: "margin_reserve",
        label: "Free slots kept for the screen's generators",
        label_fr: "Cases libres gard\u{e9}es pour les g\u{e9}n\u{e9}rateurs de l'\u{e9}cran",
        bit: 9,
        default: true,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($5F:$60 across, $61:$62 down) reported where the room frame sets the next
    // picture's scroll ($C4B9).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Every hit harmless (SubtractPlayerHealth's own invulnerability test always on) and the
    // health no longer drains with time.
    HackOption {
        key: "invincible",
        label: "Invincible (no damage, no health drain)",
        label_fr: "Invincible (aucun d\u{e9}g\u{e2}t, la sant\u{e9} ne baisse plus)",
        bit: 1,
        default: false,
    },
    // Select in a room takes the players through the game's own exit to the next level.
    HackOption {
        key: "level_select",
        label: "Level select (Select in a room: next level)",
        label_fr: "Choix du niveau (Select dans une salle : niveau suivant)",
        bit: 4,
        default: false,
    },
];
/// Name of the R.C. Pro-Am (USA) widescreen patch.
pub const RCPROAM_USA: &str = "R.C. Pro-Am (USA) widescreen";

/// Name of the R.C. Pro-Am (Europe) widescreen patch.
pub const RCPROAM_EUROPE: &str = "R.C. Pro-Am (Europe) widescreen";

/// Name of the R.C. Pro-Am (USA) (Rev 1) widescreen patch.
pub const RCPROAM_USA_REV1: &str = "R.C. Pro-Am (USA) (Rev 1) widescreen";

/// Name of the R.C. Pro-Am (Europe) (Rev 1) widescreen patch.
pub const RCPROAM_EUROPE_REV1: &str = "R.C. Pro-Am (Europe) (Rev 1) widescreen";

const RCPROAM_USA_OPTIONS: &[HackOption] = &[
    // The rival cars, the weapons and the track's objects drawn in the margins (up to 224
    // pixels): the drawing records' test across widened ($AF5A, the margins' records kept in the
    // hack's own list), the game's records counted at the sprite builder's entry (bank 1 $8009),
    // their sprites past the screen drawn on the extension's second sprite page at the race
    // frame's wait for the NMI ($A3E8), in overclock lines asked there; the objects of the
    // track's farther segments in a margin run there by their own handlers. Their bit read by
    // the code.
    HackOption {
        key: "margin_enemies",
        label: "Cars and track objects in the margins",
        label_fr: "Voitures et objets de la piste dans les marges",
        bit: 0,
        default: true,
    },
    // A track object the game does not run yet (not in the player's segment nor the next ones)
    // shown in a margin with its state put back after its draw, until the game runs it.
    HackOption {
        key: "margin_freeze",
        label: "Track objects asleep in the margins",
        label_fr: "Objets de la piste endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep track objects in grey",
        label_fr: "Objets de la piste endormis en gris",
        bit: 6,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255) for the race's logic still running at the
    // frame's end.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($33:$32 across, $37:$36 down, their fractions from the car's sub-pixels)
    // reported after the status bar's split ($A3BE).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The player's car never spun (rival bumps, oil), crashed (barriers at speed, explosions) nor
    // slowed by puddles; walls and barriers still bounce it.
    HackOption {
        key: "invincible",
        label: "Invincible (no spin, crash nor stall)",
        label_fr: "Invincible (ni t\u{ea}te-\u{e0}-queue, ni crash, ni panne)",
        bit: 1,
        default: false,
    },
    // Select in a race gives the player its laps: he wins it the game's way (results, points, the
    // next track).
    HackOption {
        key: "level_select",
        label: "Level select (Select in a race: win it, next track)",
        label_fr: "Choix du niveau (Select en course : victoire, circuit suivant)",
        bit: 4,
        default: false,
    },
];


/// Name of the Metal Gear (USA) widescreen patch.
pub const METALGEAR_USA: &str = "Metal Gear (USA) widescreen";
/// Name of the Metal Gear (Europe) widescreen patch.
pub const METALGEAR_EUROPE: &str = "Metal Gear (Europe) widescreen";
/// Name of the Metal Gear (Japan) widescreen patch.
pub const METALGEAR_JAPAN: &str = "Metal Gear (Japan) widescreen";

const METALGEAR_USA_OPTIONS: &[HackOption] = &[
    // The guards and objects of the rooms left and right drawn in the margins, still where the
    // game makes them when Snake walks in (their room's list, bank 4 `$801C`): pictures on the
    // extension's second sprite page, built by this option's hook at the NMI's call of the
    // frame's logic (`$C0AA`) once a room; with the bit off the hook is not applied.
    HackOption {
        key: "margin_enemies",
        label: "Guards of the rooms beside in the margins (still until Snake walks in)",
        label_fr: "Gardes des salles voisines dans les marges (immobiles jusqu'\u{e0} l'entr\u{e9}e de Snake)",
        bit: 0,
        default: true,
    },
    // Snake's life `$6D` kept at every damage: touch, bullets, the hurting floors, the gas rooms
    // (bank 0 `$B487`) and floors with sound `$27` (`$BA5E`), the traps. The escape timer's end
    // (bank 0 `$BF62`) still sets it to 0.
    HackOption {
        key: "invincible",
        label: "Invincible (Snake loses no life; the escape timer still kills)",
        label_fr: "Invincible (Snake ne perd pas de vie ; le compte \u{e0} rebours final tue toujours)",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255) at the NMI's call of the bank switch (`$C09E`).
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The play routine's Select test (`$D7FB`): with Left or Right held, a warp to the next or
    // previous of the game's five start places (the new game's, its four demos').
    HackOption {
        key: "level_select",
        label: "Warp (hold Left / Right, press Select in play: the game's 5 start places)",
        label_fr: "T\u{e9}l\u{e9}portation (Gauche / Droite tenu, Select en jeu : les 5 d\u{e9}parts du jeu)",
        bit: 4,
        default: false,
    },
    // The margins' pictures drawn grey (their second-page flag, `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Grey the still guards in the margins",
        label_fr: "Gardes immobiles des marges en gris",
        bit: 6,
        default: false,
    },
    // The alarm's generator (bank 0 `$A765`): a soldier it makes at the room's left or right edge
    // held by this option's hook at its last stores (`$A7BA`) and walked in from up to 64 pixels
    // out (the margin), then handed to the game where it made him (`$D824`, the objects' call);
    // drawn after the frame's logic (`$C0AD`, which writes the frame's overclock).
    HackOption {
        key: "margin_edge_spawns",
        label: "Alarm soldiers come in from the widescreen edge",
        label_fr: "Les soldats de l'alerte arrivent du bord de l'\u{e9}cran large",
        bit: 8,
        default: true,
    },
];
/// Name of the Rygar (USA) widescreen patch.
pub const RYGAR_USA: &str = "Rygar (USA) widescreen";

/// Name of the Rygar (USA) (Rev 1) widescreen patch (the USA pack).
pub const RYGAR_USA_REV1: &str = "Rygar (USA) (Rev 1) widescreen";

/// Name of the Rygar (Europe) widescreen patch.
pub const RYGAR_EUROPE: &str = "Rygar (Europe) widescreen";

/// Name of the Argos no Senshi (Japan) widescreen patch.
pub const RYGAR_JAPAN: &str = "Argos no Senshi (Japan) widescreen";

const RYGAR_USA_OPTIONS: &[HackOption] = &[
    // The objects kept, moving and drawn in the margins (up to 88 pixels): their bands across
    // (bank 5 $B107) widened, their sprites placed there (bank 3 $80B4, $80F8), kept out of the
    // touches past the original's band ($AD98, $AD0A); their bit read by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An object of the area's list made ahead (the columns past the game's, read by task 4's
    // wrapper) waits, its routine not run (bank 5 $AF7A), until it reaches the place the game
    // makes it at (x 256, or 0 scrolling left); drawn with the frame its first run gives.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // An asleep object gives its slots back: a record in hack RAM (its two spawn ids, its place
    // in the area, its picture) drawn through the game's sprite build in a lent slot (bank 3
    // $803D), made again by the game's spawn $CD46 where it wakes (the enemies' task's word
    // $C1BA).
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until the screen's edge)",
        label_fr: "Ennemis fig\u{e9}s sans case (images jusqu'au bord de l'\u{e9}cran)",
        bit: 10,
        default: false,
    },
    // The area's timed generator (bank 6 $AB0F) makes its enemy at the wide view's edge (bank 6
    // $AB7E) instead of the screen's, in a side view; the game's limit $31 kept.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // On: Rygar's weapon (slot 1) drawn back at the screen's edges as by the game (bank 5 $AC6D)
    // and never touching the objects past the original's band (bank 5 $AD0A). Off: its x on 9
    // bits, it reaches into the margins (bank 5 $AC6A), drawn there and hitting their objects.
    HackOption {
        key: "rygar_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // The objects past the original's band are not counted in the area's limit (bank 6 $9114),
    // and the hack's spawns (ahead, at the wide edge) leave three enemy slots to the game's own.
    HackOption {
        key: "margin_reserve",
        label: "Extra room for the margins' enemies",
        label_fr: "Place en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // Nearly a frame more of CPU time (overclock 255) and every task of the frame run (the tasks'
    // budget $C163 CMP #$68 made $FF): no frame skips a task.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($15:$17 across, $14:$16 down, the fractions in the high nibbles) reported after
    // the frame's tasks ($C135), in play only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The one loss of life (bank 5 $AEAD, an enemy's touch or shot) takes nothing; pits still
    // kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits still kill)",
        label_fr: "Invincible (les trous tuent toujours)",
        bit: 1,
        default: false,
    },
    // Up or Down held and Select pressed in play (bank 6 $802D, not paused): the next or previous
    // of the 16 areas' first entrances, entered as a door enters it ($1D, state 6).
    HackOption {
        key: "level_select",
        label: "Level select (hold Up or Down, press Select: next or previous area)",
        label_fr: "Choix du niveau (Haut ou Bas maintenu, Select : zone suivante ou pr\u{e9}c\u{e9}dente)",
        bit: 4,
        default: false,
    },
];

/// Name of the Battle of Olympus (USA) widescreen patch.
pub const BATTLEOFOLYMPUS_USA: &str = "The Battle of Olympus (USA) widescreen";

/// Name of the Battle of Olympus (Europe) widescreen patch.
pub const BATTLEOFOLYMPUS_EUROPE: &str = "The Battle of Olympus (Europe) widescreen";

/// Name of the Olympus no Tatakai (Japan) widescreen patch.
pub const BATTLEOFOLYMPUS_JAPAN: &str = "Olympus no Tatakai (Japan) widescreen";

const BATTLEOFOLYMPUS_USA_OPTIONS: &[HackOption] = &[
    // The room's enemies drawn in the margins (up to 248 pixels): the sprite helpers' column tests
    // and the handlers' whole-object tests take the margins, the sprites' high bytes kept through
    // the copy to the page; their bit read by the pack's code.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The game puts an enemy more than 256 pixels from Orpheus back in its first state, neither run
    // nor drawn ($902C): on, such an enemy in its first state in the wide view is drawn there asleep,
    // as the game left it, and wakes where the game wakes it (or when the fire hits it), one on its
    // way stays awake; off, it is run awake in the wide view.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: the Staff of Fennel's fire removed at the screen's edge as in the original ($8828). Off:
    // it flies on in the margins and hits the enemies there.
    HackOption {
        key: "orpheus_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // The flying enemies that come back from the screen's edge ($8058) come from 32 pixels past the
    // wide view's edge instead, out of sight.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "G\u{e9}n\u{e9}rateurs d'ennemis repouss\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The playfield's scroll ($28 x 8 + $25) reported after the play frame's scroll update
    // ($C0B5), with Orpheus' x fraction ($52) while the camera follows him.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The enemies' touch and their shots harmless (the game's own blinking after a hit, $66, seen
    // by both touch tests); pits and the sea still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits and the sea still kill)",
        label_fr: "Invincible (les trous et la mer tuent toujours)",
        bit: 1,
        default: false,
    },
    // In play, Left or Right held and Select pressed: the previous or next of the areas 0-5,
    // through the game's own change of area ($44, $C111); Select alone opens the menu.
    HackOption {
        key: "level_select",
        label: "Level select (hold Left / Right, press Select: area warp)",
        label_fr: "Choix du niveau (Gauche / Droite tenu, Select : t\u{e9}l\u{e9}portation de r\u{e9}gion)",
        bit: 4,
        default: false,
    },
];

/// Name of the Dragon Warrior IV (USA) widescreen patch.
pub const DRAGONWARRIOR4_USA: &str = "Dragon Warrior IV (USA) widescreen";
/// Name of the Dragon Quest IV (Japan) widescreen patch.
pub const DRAGONQUEST4_JAPAN: &str = "Dragon Quest IV (Japan) widescreen";
/// Name of the Dragon Quest IV (Japan) (Rev 1) widescreen patch.
pub const DRAGONQUEST4_JAPAN_REV1: &str = "Dragon Quest IV (Japan) (Rev 1) widescreen";

const DRAGONWARRIOR4_USA_OPTIONS: &[HackOption] = &[
    // The people of the towns, castles and caves (the maps' only moving things: the fights are
    // random, on their own screen) drawn in the margins on the extension's second sprite page, from
    // their place and picture (bank 15 $E1D3), the game's own sprites and logic untouched.
    HackOption {
        key: "margin_enemies",
        label: "People in the margins",
        label_fr: "Habitants dans les marges",
        bit: 0,
        default: true,
    },
    // Nearly a frame more of CPU time (overclock 255, the NMI's free bytes $C1B9): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera of the field's object pass ($EC:$EA, $ED:$EB) reported at the field's wait
    // ($CA08), the frame's work done: x and y with their fractions.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // No hit point lost by a party member ($6002 + 30 n, the companions' $6110 and $6116): the
    // battles' stat subtraction (bank 16 $8460), the status operation's death (bank 16 $96E4,
    // Beat, Defeat), the field's damage (bank 30 $B20E: the poison, the hurting floors).
    HackOption {
        key: "invincible",
        label: "Invincible (no hit points lost, no instant death)",
        label_fr: "Invincible (aucun point de vie perdu, pas de mort instantan\u{e9}e)",
        bit: 1,
        default: false,
    },
    // In the field, Select newly pressed (on foot, standing): the next place the party knows of
    // the Return spell's, through the game's own Return (bank 30 functions 43 and 44: refused
    // where the spell is, in a cave, a tower, during some events); the story's flags unchanged.
    HackOption {
        key: "level_select",
        label: "Level select (in the field, Select: the next Return destination)",
        label_fr: "S\u{e9}lecteur de niveau (sur le terrain, Select : la destination de Retour suivante)",
        bit: 4,
        default: false,
    },
];

/// Name of the Destiny of an Emperor (USA) widescreen patch.
pub const DESTINYEMPEROR_USA: &str = "Destiny of an Emperor (USA) widescreen";
/// Name of the Tenchi o Kurau (Japan) widescreen patch.
pub const TENCHIOKURAU_JAPAN: &str = "Tenchi o Kurau (Japan) widescreen";
/// Name of the Tenchi o Kurau (Japan) (Rev 1) widescreen patch.
pub const TENCHIOKURAU_JAPAN_REV1: &str = "Tenchi o Kurau (Japan) (Rev 1) widescreen";

const DESTINYEMPEROR_USA_OPTIONS: &[HackOption] = &[
    // The people of the maps (the maps' only moving things: the fights are random or scripted,
    // on their own screen) drawn in the margins on the extension's second sprite page, from their
    // block and the game's 8-bit x (the field's sprite build $F6EF, the wait before a menu $F186),
    // the game's own sprites and logic untouched; the NMI's count ($EEE0) sets the frame.
    HackOption {
        key: "margin_enemies",
        label: "People in the margins",
        label_fr: "Habitants dans les marges",
        bit: 0,
        default: true,
    },
    // The drawing alone: the game's person goes on as in the original (its steps and the random
    // numbers they draw untouched); on, a person out of the game's window around the leader
    // ($F79F bit 0) is drawn in the margins as it was when it left the window, a copy in the
    // hack's RAM, until it is back in the window; off, each person drawn where it is.
    HackOption {
        key: "margin_freeze",
        label: "People of the margins shown still (as they left the screen)",
        label_fr: "Habitants des marges montr\u{e9}s immobiles (comme ils ont quitt\u{e9} l'\u{e9}cran)",
        bit: 5,
        default: false,
    },
    // The still copies of the margins drawn grey (the second page's asleep flag).
    HackOption {
        key: "margin_freeze_tint",
        label: "Still people in grey",
        label_fr: "Habitants immobiles en gris",
        bit: 6,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, the NMI's $EEFF): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The scroll the next NMI writes ($FD, $FF bit 0, $FC), in world pixels from the leader's
    // block, reported at the field frame's wait ($F70A): x and y (the game scrolls whole pixels).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // No soldier lost by a party general ($60D0 + 4 n, n 0-6): the battles' damage (bank 14
    // $9916), the effect that takes a general out (bank 14 $BA8D), the event that halves them
    // (bank 13 $AB2F), the field's loss ($E5B1: the food run out, the hurting ground).
    HackOption {
        key: "invincible",
        label: "Invincible (no soldiers lost, in battle or in the field)",
        label_fr: "Invincible (aucun soldat perdu, en combat ni sur le terrain)",
        bit: 1,
        default: false,
    },
    // In the field, B held and Select newly pressed, standing (the menu's test $F152): the next
    // place the party has been in ($6700 bit 1), entered through its door on the world map as
    // when walked in (the door records of bank 7, the way in $BC67); the story's flags unchanged.
    HackOption {
        key: "level_select",
        label: "Level select (in the field, hold B and press Select: the next place visited)",
        label_fr: "S\u{e9}lecteur de niveau (sur le terrain, B tenu et Select : le lieu visit\u{e9} suivant)",
        bit: 4,
        default: false,
    },
];

/// Name of the Dragon Warrior III (USA) widescreen patch.
pub const DRAGONWARRIOR3_USA: &str = "Dragon Warrior III (USA) widescreen";
/// Name of the Dragon Quest III (Japan) widescreen patch.
pub const DRAGONQUEST3_JAPAN: &str = "Dragon Quest III (Japan) widescreen";
/// Name of the Dragon Quest III (Japan) (Rev 1) widescreen patch.
pub const DRAGONQUEST3_JAPAN_REV1: &str = "Dragon Quest III (Japan) (Rev 1) widescreen";

const DRAGONWARRIOR3_USA_OPTIONS: &[HackOption] = &[
    // The people of the towns and castles (the maps' only people: the fights are random) drawn
    // in the margins from their records, on the second sprite page (in the NMI, $C999). Off: the
    // original screen and the original timing.
    HackOption {
        key: "margin_enemies",
        label: "People in the margins",
        label_fr: "Habitants dans les marges",
        bit: 0,
        default: true,
    },
    // The game steps a person only while its cell is on the screen (bank 13 $96F0, $9B95): on, the
    // people of the margins stand still as the game keeps them off the screen (they still turn
    // round); off, they walk there as on the screen (the two screen tests made the wide view's,
    // a person without sprites stepping without their update, $9736), drawn on the second page.
    HackOption {
        key: "margin_freeze",
        label: "People of the margins still (as the game keeps them off the screen)",
        label_fr: "Habitants des marges immobiles (comme le jeu les garde hors de l'\u{e9}cran)",
        bit: 5,
        default: false,
    },
    // The still people of the margins drawn grey (the second page's asleep flag).
    HackOption {
        key: "margin_freeze_tint",
        label: "Still people in grey",
        label_fr: "Habitants immobiles en gris",
        bit: 6,
        default: false,
    },
    // A party member's hit points less the damage (bank 0 $9302, the one routine that takes hit
    // points) take nothing.
    HackOption {
        key: "invincible",
        label: "Invincible (no hit points lost)",
        label_fr: "Invincible (aucun point de vie perdu)",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255, at the NMI's sound call $C981): no lag
    // frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The map pixel at the screen's top left, across and down, reported at the main loop's wait
    // for the next frame ($C341): the player's cell less 8 and 7, less the step's lag ($87).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Select in the field ($CD7D): the next of the Return spell's 20 places (Left + Select: the
    // previous), set by the spell's own code (bank 6 $B59D), then the spell's own way there
    // ($B561).
    HackOption {
        key: "level_select",
        label: "Level select (in the field, Select: the next town, Left + Select: the previous)",
        label_fr: "S\u{e9}lecteur de niveau (sur le terrain, Select : la ville suivante, Gauche + Select : la pr\u{e9}c\u{e9}dente)",
        bit: 4,
        default: false,
    },
];

/// Name of the Ninja Gaiden II (USA) widescreen patch.
pub const NINJAGAIDEN2_USA: &str = "Ninja Gaiden II (USA) widescreen";

/// Name of the Ninja Gaiden II (USA, Virtual Console) widescreen patch.
pub const NINJAGAIDEN2_VC: &str = "Ninja Gaiden II (USA, Virtual Console) widescreen";

/// Name of the Ninja Gaiden Episode II (USA, Sample) widescreen patch.
pub const NINJAGAIDEN2_SAMPLE: &str = "Ninja Gaiden Episode II (USA, Sample) widescreen";

/// Name of the Shadow Warriors II (Europe) widescreen patch.
pub const NINJAGAIDEN2_EUROPE: &str = "Shadow Warriors II (Europe) widescreen";

/// Name of the Ninja Ryuuken Den II (Japan) widescreen patch.
pub const NINJAGAIDEN2_JAPAN: &str = "Ninja Ryuuken Den II (Japan) widescreen";

const NINJAGAIDEN2_USA_OPTIONS: &[HackOption] = &[
    // The area's enemies and orbs made, living and drawn in the margins: the enemy list ($C56F) and
    // the orbs' list ($9F30) read up to M / 16 blocks ahead, the removal band ($D478, $D494) moved
    // out by M, the enemies that come from behind Ryu made at the wide view's edge, the behaviours
    // translated and the ground read from the layout outside the screen (`wide_nmi`, WV_MO). The
    // pack's component of that name: every widescreen hook, so that off the game is the original.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy the list makes ahead runs its first turns, then sleeps (no behaviour, no move of
    // its own, no collisions) until it is on the screen, where the game would have made it, or a
    // reaching attack hits it (`wide_behaviour`, SLEEP).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: Ryu's special weapons removed at the screen's edge and nothing outside the screen hit
    // (`wide_hit_x`, `move_gate`). Off: the weapons fly on in the margins and the sword and the
    // weapons hit what is there, from the 16-bit distances.
    HackOption {
        key: "ryu_attacks_4_3",
        label: "Ryu's attacks limited to 4:3",
        label_fr: "Attaques de Ryu limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // Awake enemies made ahead (margin_freeze off) live in four records of the extension's RAM,
    // run each frame through a lent slot, not in the game's slots, which the game's own enemies
    // always find (`reserve_run`). Off: they take the game's slots, three kept free.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back: a picture drawn through a slot lent for the sprite build
    // alone, made again by the game at its own block (`slotless_capture`).
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255), written at the NMI's start: no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($3B:$3A, fraction $39) reported at the play loop's wait ($E242), its logic done.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The touch of enemies and their shots, the spikes and the fire take no health ($CBFC,
    // $CC6D); the knockback stays, pits and the timer still kill.
    HackOption {
        key: "invincible",
        label: "Invincible (pits and the timer still kill)",
        label_fr: "Invincible (les trous et le temps tuent toujours)",
        bit: 1,
        default: false,
    },
    // The game's own debug stage select ($DC37), whose call at a new game the game left out
    // ($CD36): A+Right / A+Left change the area, Start plays it.
    HackOption {
        key: "level_select",
        label: "Level select (new game: A+Right / A+Left, then Start)",
        label_fr: "Choix du niveau (nouvelle partie : A+Droite / A+Gauche, puis Start)",
        bit: 4,
        default: false,
    },
];

/// Name of the Willow (USA) widescreen patch.
pub const WILLOW_USA: &str = "Willow (USA) widescreen";

/// Name of the Willow (Europe) widescreen patch.
pub const WILLOW_EUROPE: &str = "Willow (Europe) widescreen";

/// Name of the Willow (Japan) widescreen patch.
pub const WILLOW_JAPAN: &str = "Willow (Japan) widescreen";

const WILLOW_USA_OPTIONS: &[HackOption] = &[
    // The five additions to the life taken ($79: an enemy's touch and shots $D470 with the area's
    // extra $D465, a hit an enemy's own code deals bank 5 $ACBA, the poison tiles bank 6 $84B6,
    // the hurting places bank 6 $8592) made nothing: the push back and the blinking stay the
    // game's. Nothing kills at once in Willow (the life at 0 is the only death).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255) at the NMI's sound call ($C0EB): no lag
    // frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera (the screen $42 / $43 and the scroll $25 / $24) reported at the play frame's and
    // the screen scroll's wait for the NMI ($DF45, $DCE6): the scrolls from one screen to the
    // next, across and down, made smooth.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling between screens (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} entre les \u{e9}crans (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // Left or Right held and Select pressed in play (bank 6 $801C): the previous or next of the
    // game's 8 restart places (bank 6 $B90C), through the continue's end ($DE44).
    HackOption {
        key: "level_select",
        label: "Warp to places (hold Left / Right, press Select)",
        label_fr: "T\u{e9}l\u{e9}portation (Gauche / Droite tenu, Select)",
        bit: 4,
        default: false,
    },
];


/// Name of the River City Ransom (USA) widescreen patch.
pub const RIVERCITYRANSOM_USA: &str = "River City Ransom (USA) widescreen";

/// Name of the Street Gangs (Europe) widescreen patch.
pub const STREETGANGS_EUROPE: &str = "Street Gangs (Europe) widescreen";

/// Name of the Street Gangs (Europe) (Virtual Console) widescreen patch.
pub const STREETGANGS_EUROPE_VC: &str = "Street Gangs (Europe) (Virtual Console) widescreen";

/// Name of the Downtown Nekketsu Monogatari (Japan) widescreen patch.
pub const DOWNTOWN_NEKKETSU_JAPAN: &str = "Downtown Nekketsu Monogatari (Japan) widescreen";

/// Name of the Downtown Nekketsu Monogatari (Japan) (Virtual Console) widescreen patch.
pub const DOWNTOWN_NEKKETSU_JAPAN_VC: &str =
    "Downtown Nekketsu Monogatari (Japan) (Virtual Console) widescreen";

const RIVERCITYRANSOM_USA_OPTIONS: &[HackOption] = &[
    // The gang members, the weapons, the people and the bosses drawn in the margins (the sprite
    // build's x tests, $EF2B); a running gang member removed past the margin instead of at the
    // screen's edge ($967F of bank 12), a walking one turned back 10 pixels past it ($93A1).
    HackOption {
        key: "margin_enemies",
        label: "Gang members and objects in the margins",
        label_fr: "Membres des gangs et objets dans les marges",
        bit: 0,
        default: true,
    },
    // The gang spawner's spawn points ($BC16 of bank 9): the first one off the wide view instead
    // of off the screen, the game's own test when none is.
    HackOption {
        key: "margin_edge_spawns",
        label: "Gang members arrive from past the widescreen edge",
        label_fr: "Membres des gangs arrivant d'au-del\u{e0} du bord du widescreen",
        bit: 8,
        default: true,
    },
    // The game's two gates that hold an object off the screen until it is 16 to 240 pixels into it
    // (a boss's wait for its fight, $B4AC of bank 9; a gang member's come-in mark, $9BF0 of bank
    // 12): on, kept on the 4:3 view (a boss starts its fight on the screen); off, widened to the wide
    // view (it starts in the margin). Not tinted: a waiting boss has no sprites.
    HackOption {
        key: "margin_freeze",
        label: "Bosses start their fight only on the 4:3 screen",
        label_fr: "Les chefs ne commencent leur combat qu'\u{e0} l'\u{e9}cran 4:3",
        bit: 5,
        default: false,
    },
    // The hit loop's boxes (bank 8, $82DC): on, the game's (0 <= x - camera < 256: no hit in the
    // margins); off, the wide view's (punches and thrown weapons hit there).
    HackOption {
        key: "alex_attacks_4_3",
        label: "Attacks limited to 4:3 (no hits in the margins)",
        label_fr: "Attaques limit\u{e9}es au 4:3 (pas de coups dans les marges)",
        bit: 7,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255) from the play NMI's first call ($F16D).
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($DD:$DC less $3B) reported at the play loop's scroll for the next picture
    // ($F2A2).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A hit (bank 8, $8CF1) or a grab (bank 13, $A8C6) takes no stamina from a player.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Select with Down or Up held ($F7AC) goes to the next or previous district's start (the
    // game's respawn points, $F49A), through its own change of section.
    HackOption {
        key: "level_select",
        label: "Level select (hold Down / Up, press Select: next / previous district)",
        label_fr: "Choix du niveau (Bas / Haut tenu, Select : quartier suivant / pr\u{e9}c\u{e9}dent)",
        bit: 4,
        default: false,
    },
];
/// Name of the Wizards & Warriors (USA) widescreen patch.
pub const WIZARDSANDWARRIORS_USA: &str = "Wizards & Warriors (USA) widescreen";
/// Name of the Wizards & Warriors (USA) (Rev 1) widescreen patch.
pub const WIZARDSANDWARRIORS_REV1: &str = "Wizards & Warriors (USA) (Rev 1) widescreen";
/// Name of the Wizards & Warriors (Europe) widescreen patch (PAL).
pub const WIZARDSANDWARRIORS_EUROPE: &str = "Wizards & Warriors (Europe) widescreen";
/// Name of the Densetsu no Kishi Elrond (Japan) widescreen patch.
pub const WIZARDSANDWARRIORS_JAPAN: &str = "Densetsu no Kishi Elrond (Japan) widescreen";
/// Name of the Tale-EnE (Japan) (Beta) widescreen patch.
pub const WIZARDSANDWARRIORS_BETA: &str = "Tale-EnE (Japan) (Beta) widescreen";

const WIZARDSANDWARRIORS_USA_OPTIONS: &[HackOption] = &[
    // The enemies made, moving and drawn in the margins (up to 128 pixels): the enemy list's
    // spawner (bank 2 $EDC6/$EDCD) run for the margins first, the sprite builder's band (bank 3
    // $FA87, the margins' objects drawn after the split from $81B6) and its emitters.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy made from the list in a margin waits, its handler not run (bank 0 $8A20), until it
    // reaches the place the game makes its enemies at.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (the sprite flags of the extension).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // Kuros' item shots (slot 1) unseen past the screen's edge, as in the original.
    HackOption {
        key: "kuros_attacks_4_3",
        label: "Kuros' shots limited to 4:3",
        label_fr: "Tirs de Kuros limit\u{e9}s au 4:3",
        bit: 7,
        default: false,
    },
    // The enemies the game's generator makes at the screen's edge rather than from the list
    // (bank 0 $A5E1, the flying ones of some levels) made at the wide view's edge.
    HackOption {
        key: "margin_edge_spawns",
        label: "Edge enemies come in at the widescreen edge",
        label_fr: "Ennemis des bords n\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // A margin spawn leaves two enemy slots free for the game's own; else it waits and is made
    // again later, never lost (the spawner's start, bank 2 $ED93, and the make, $F24B).
    HackOption {
        key: "margin_reserve",
        label: "Margin enemies leave room for the game's",
        label_fr: "Les ennemis des marges laissent de la place au jeu",
        bit: 9,
        default: true,
    },
    // An asleep enemy gives its slot back and is drawn from a record until it wakes (bank 0
    // $81B6, after the status bar's split).
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot",
        label_fr: "Ennemis endormis sans case",
        bit: 10,
        default: false,
    },
    // Extra CPU time each frame after the NMI's work (overclock 255, bank 0 $8852), ended at the
    // main loop's wait.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera reported to Zaxnes after the frame's logic (bank 0 $885C), in play only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A testing aid, bytes only: every hurt goes through bank 0 $E328, made a no-op as during the
    // game's own blinking after a hit; the life no longer drains (bank 1 $B448).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // A testing aid: Select while paused starts the next level at its first area, as a boss's door
    // does (bank 0 $B21C, $B843).
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next level)",
        label_fr: "Choix du niveau (pause, puis Select : niveau suivant)",
        bit: 4,
        default: false,
    },
];


/// Name of the Teenage Mutant Ninja Turtles (USA) widescreen patch.
pub const TMNT_USA: &str = "Teenage Mutant Ninja Turtles (USA) widescreen";

/// Name of the Teenage Mutant Ninja Turtles (Europe) widescreen patch.
pub const TMNT_EUROPE: &str = "Teenage Mutant Hero Turtles (Europe) widescreen";
/// Name of the Teenage Mutant Ninja Turtles (Europe (Virtual Console)) widescreen patch.
pub const TMNT_EUROPE_VC: &str = "Teenage Mutant Hero Turtles (Europe) (Virtual Console) widescreen";
/// Name of the Teenage Mutant Ninja Turtles (Italy) widescreen patch.
pub const TMNT_ITALY: &str = "Teenage Mutant Ninja Turtles (Italy) widescreen";
/// Name of the Gekikame Ninja Den (Japan) widescreen patch.
pub const TMNT_JAPAN: &str = "Gekikame Ninja Den (Japan) widescreen";
/// Name of the Gekikame Ninja Den (Japan) (Virtual Console) widescreen patch.
pub const TMNT_JAPAN_VC: &str = "Gekikame Ninja Den (Japan) (Virtual Console) widescreen";

const TMNT_USA_OPTIONS: &[HackOption] = &[
    // The enemies made, moving and drawn in the margins (up to 128 pixels): the enemy lists read
    // ahead out by the margin (a wide pass before the game's), the objects' x given a ninth bit,
    // their band moved out, their sprites drawn there. A component: its hooks are applied only with
    // the option on, and its code takes none of the game's frame time (the timeless zone).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An enemy made in a margin is not run (no handler, no motion) until it is on the screen past
    // the place the game makes its enemies at (x 7 to 248).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // On: the turtle's own objects (slots 1-4: his weapon's hit box, his thrown weapons) keep
    // the game's band, removed at the 4:3 edge as the original's. Off: the thrown weapons fly on
    // into the margins and hit the enemies there.
    HackOption {
        key: "turtle_attacks_4_3",
        label: "Attacks limited to 4:3",
        label_fr: "Attaques limit\u{e9}es au 4:3",
        bit: 7,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera of the next picture ($03DE, one frame behind $50:$4F; x, its fraction $6C, y
    // $52:$51) reported in the NMI's scroll copy ($C44C), in play only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The turtle's health never lowered by enemies, their shots, the hurting tiles, the river's
    // weeds or the overworld's hazards; falls and time limits still end a turtle.
    HackOption {
        key: "invincible",
        label: "Invincible (falls still kill)",
        label_fr: "Invincible (les chutes tuent toujours)",
        bit: 1,
        default: false,
    },
    // On the information screen (Start), Select starts the next area (1-6) the way the game's
    // continue does.
    HackOption {
        key: "level_select",
        label: "Level select (Start, then Select: next area)",
        label_fr: "Choix du niveau (Start, puis Select : zone suivante)",
        bit: 4,
        default: false,
    },
    // A spawn of the game's own (its list's pass, its generators) finding every slot taken takes
    // the slot of an object in a margin (one the original would not have); that object waits in
    // hack RAM, its slot's bytes kept and drawn still in its margin, and is put back once its slot
    // is free, or in any free slot of that search once it reaches the screen (removed if none).
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // An asleep enemy of a margin gives its slot back once its picture is set: a picture drawn by
    // the game's own sprite build in a slot lent for the draw alone, made again by the game's own
    // list pass where it would have made it.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot (pictures until they wake)",
        label_fr: "Ennemis endormis sans case (images jusqu'au r\u{e9}veil)",
        bit: 10,
        default: false,
    },
];

/// The options of the Kirby's Adventure pack.
const KIRBY_OPTIONS: &[HackOption] = &[
    // Kirby's checklists of state changes (one per state and ability, banks $14-$19) test the
    // attack (B) then the jump (A) first: a button pressed on the frame Kirby turns round,
    // starts walking or crouches is no longer lost. Our own reordering from our disassembly.
    HackOption {
        key: "input_priority",
        label: "Jump and attack first",
        label_fr: "Saut et attaque prioritaires",
        bit: 0,
        default: false,
    },
    // A testing aid: no damage and no knock-back from enemies and spikes (pits still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // A testing aid: Select takes Kirby to the next level, through its world's hub door (the
    // game's own entry), the boss after a world's levels, then the next world. Select no longer
    // drops the ability. Bit 8: an aid only, the ROM's $500A bits all taken.
    HackOption {
        key: "level_select",
        label: "Level select (Select: next level)",
        label_fr: "Sélection de niveau (Select : niveau suivant)",
        bit: 8,
        default: false,
    },
    // 255 lines of overclock and no frame lost to an NMI that came while the frame ran.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The enemies and objects in the margins (owner request): spawned a margin further than
    // the game does while 3 enemy slots are free at least (else as the game does, at its own
    // column), kept until they leave the margins, their sprites drawn there.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // The enemies a margin spawns wait there, drawn, their scripts not run, until they are on
    // the original screen, where the game would spawn them (owner request: the original
    // gameplay); off (by default, owner's choice), they play at once.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The enemies asleep in the margins drawn in grey.
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Kirby and what he throws (star, puffs: slots 0 to 8) drawn and kept on the original
    // screen only, as in the game: his attacks do not reach the margins.
    HackOption {
        key: "kirby_attacks_4_3",
        label: "Kirby's attacks limited to 4:3",
        label_fr: "Attaques de Kirby limitées au 4:3",
        bit: 7,
        default: false,
    },
    // Experimental (owner request), in the Hacks: the playfield shifted by the camera's
    // fraction of a pixel, which the pack's code reports (`report_camera`), the sprites that move
    // with the camera left where they are.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
];

/// Name of the IronSword: Wizards & Warriors II (USA) widescreen patch.
pub const IRONSWORD_USA: &str = "IronSword: Wizards & Warriors II (USA) widescreen";

/// Name of the IronSword: Wizards & Warriors II (Europe) widescreen patch.
pub const IRONSWORD_EUROPE: &str = "IronSword: Wizards & Warriors II (Europe) widescreen";

const IRONSWORD_USA_OPTIONS: &[HackOption] = &[
    // IRONSWORD_OPTIONS_BEGIN
    // The room's list read for the margins (bank 0 $EB19: its objects, the treasures, keys and
    // items, made within [-48 - OM, 304 + OM) of the camera, the game's work on a margin's
    // entry held and its scan going on past it as the original's; the spawn points stay the
    // game's), and every object's sprites drawn in the margins by a second pass after the status
    // bar's split (bank 0 $87EA).
    HackOption {
        key: "margin_enemies",
        label: "Treasures and enemies in the margins",
        label_fr: "Tr\u{e9}sors et ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // An object of the list made in a margin waits, its handler not run (the objects' loop,
    // bank 7 $8012) and the spells passing it (bank 0 $8E3F), until it reaches the game's band;
    // off, it is awake, its handler and the spells' test on it run held (no frame time) until then.
    HackOption {
        key: "margin_freeze",
        label: "Treasures and enemies asleep in the margins",
        label_fr: "Tr\u{e9}sors et ennemis endormis dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep ones drawn in grey (the sprite flags of the extension).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep ones in grey",
        label_fr: "Endormis en gris",
        bit: 6,
        default: false,
    },
    // Kuros' spells (slots 1-2, they end on a timer) unseen past the screen's edge, as in the
    // original, and passing the margins' objects, which the original's spells cannot find; off,
    // drawn in the margins and hitting there.
    HackOption {
        key: "kuros_attacks_4_3",
        label: "Kuros' spells shown in 4:3 only",
        label_fr: "Sorts de Kuros visibles en 4:3 seulement",
        bit: 7,
        default: false,
    },
    // The generators' flying enemies (bank 0 $F3E1, bank 4 $F9DD) made at the wide view's edge
    // rather than 32 pixels past the screen's.
    HackOption {
        key: "margin_edge_spawns",
        label: "Edge enemies come in at the widescreen edge",
        label_fr: "Ennemis des bords n\u{e9}s au bord du widescreen",
        bit: 8,
        default: true,
    },
    // A margin's object of the list leaves two item slots free for the game's own; else it
    // waits and is made later, never lost (bank 0 $EB75).
    HackOption {
        key: "margin_reserve",
        label: "Margin objects leave room for the game's",
        label_fr: "Les objets des marges laissent de la place au jeu",
        bit: 9,
        default: true,
    },
    // An asleep object of the list takes no slot: a picture drawn from the list until the game
    // makes it in its band (bank 0 $EB75, the second pass).
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep objects take no slot",
        label_fr: "Objets endormis sans case",
        bit: 10,
        default: false,
    },
    // Extra CPU time each frame (overclock 255, bank 0 $87BE), ended at the game's wait.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera reported to Zaxnes where the next picture's scroll is decided (bank 0 $87C8).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A testing aid, bytes only: every hurt of the life $6A (bank 0, eleven SBC) made a
    // subtraction of 0; the knock-back stays.
    HackOption {
        key: "invincible",
        label: "Invincible (hits still push Kuros back)",
        label_fr: "Invincible (les coups repoussent toujours Kuros)",
        bit: 1,
        default: false,
    },
    // A testing aid: Select while paused (bank 0 $84B3) ends the pause and takes Kuros to the next
    // domain's main room the doors' way (bank 0 $87DC, $9CDA).
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next domain)",
        label_fr: "Choix du niveau (pause, puis Select : domaine suivant)",
        bit: 4,
        default: false,
    },
    // IRONSWORD_OPTIONS_END
];

/// Name of the Former Dawn hack of the host (lot FD-SMOOTH).
pub const FORMER_DAWN: &str = "Former Dawn";

/// Name of the Former Dawn (demo v3.2, N8 Pro build) widescreen pack.
pub const FORMER_DAWN_N8: &str = "Former Dawn (N8 Pro)";

/// The hacks of the host alone (lot FD-SMOOTH): no byte of the ROM changed, their options read
/// by the core only. Kept apart from the catalogue, whose every entry patches the ROM or brings a
/// hack pack; found by the ROM's data CRC ([`host_hack_for`]). Empty since lot WAG-FORMERDAWN:
/// Former Dawn, its only one, has a hack pack in the catalogue.
static HOST_HACKS: [BuiltinPatch; 0] = [];

/// The options of the Former Dawn pack (`formerdawnwide`).
const FORMER_DAWN_OPTIONS: &[HackOption] = &[
    // The map's entities in the margins (the culling of bank 498 $AAF8 widened by the objects'
    // margin, at most 128): drawn there after the game's own, their handlers run ($FA91) unless
    // margin_freeze is on; they collide as the original's off the screen (not at all). Its hooks
    // are a pack component.
    HackOption {
        key: "margin_enemies",
        label: "People and enemies in the margins",
        label_fr: "Personnages et ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // The game's own sleep off the screen ($FA67 runs only the entities with +$B5 clear) kept in
    // the margins: their entities drawn still, their handlers not run.
    HackOption {
        key: "margin_freeze",
        label: "Asleep in the margins (people and enemies as off the screen)",
        label_fr: "Endormis dans les marges (personnages et ennemis comme hors de l'\u{e9}cran)",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep people and enemies in grey",
        label_fr: "Personnages et ennemis endormis en gris",
        bit: 6,
        default: false,
    },
    // Nearly a frame more of CPU time (overclock 255), from the NMI ($E73E): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($91:$90 across, $93:$92 down, the culling's) reported at the culling's start
    // (bank 498 $AAD8), where the next picture's camera is final: walking, its third of a pixel
    // from the three-frame beat ($05E4); running, half a pixel every other step; field only.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "D\u{e9}filement liss\u{e9} (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The damage of a hit taken (bank 496 $C503, bank 494 $A206) leaves the player's life; the
    // turn-based fights' own battle engine is left as the game's.
    HackOption {
        key: "invincible",
        label: "Invincible (real-time combat)",
        label_fr: "Invincible (combat en temps r\u{e9}el)",
        bit: 1,
        default: false,
    },
    // Up held and Select pressed in the field ($F79A) takes the player out of the map the way an
    // exit does, to the next of the demo's outdoor places (the town, the world map, the maps
    // west and east); the press changes no weapon.
    HackOption {
        key: "level_select",
        label: "Level select (hold Up, press Select in the field: next place)",
        label_fr: "Choix du niveau (Haut tenu, Select sur le terrain : lieu suivant)",
        bit: 4,
        default: false,
    },
];

/// The hack of the host made for the ROM whose data CRC is `crc`, if any.
#[must_use]
pub fn host_hack_for(crc: u32) -> Option<&'static BuiltinPatch> {
    HOST_HACKS.iter().find(|patch| patch.source_crc == crc)
}

/// The options of the Faxanadu pack: testing aids, off by default.
const FAXANADU_OPTIONS: &[HackOption] = &[
    HackOption {
        key: "level_select",
        label: "Level select (hold at START: up Apolune, up+B Forepaw, up+A Mascon, up+A+B Victim, down Conflate, down+B Daybreak, down+A Dartmoor)",
        label_fr: "Sélection de niveau (maintenir sur START : haut Apolune, haut+B Forepaw, haut+A Mascon, haut+A+B Victim, bas Conflate, bas+B Daybreak, bas+A Dartmoor)",
        bit: 0,
        default: false,
    },
    // No HP lost (a hit still throws the hero back).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // The shops always find gold enough; paying or getting gold fills the purse to 9,999,999.
    HackOption {
        key: "infinite_money",
        label: "Infinite money",
        label_fr: "Argent infini",
        bit: 2,
        default: false,
    },
];

/// Faxanadu (USA)'s options: the aids of every build, plus two of its own pack (lot
/// WIDE-PARITY). The enemies' options of the other widescreen games have no meaning here: the
/// game is one room of 256 pixels at a time, every object kept in it (`faxanaduwide`,
/// `tools/build_pack.py`).
const FAXANADU_USA_OPTIONS: &[HackOption] = &[
    FAXANADU_OPTIONS[0],
    FAXANADU_OPTIONS[1],
    FAXANADU_OPTIONS[2],
    // The camera `$0D:$0C` reported at the frame's wait: the 4-pixel steps of a slide between
    // two rooms drawn between frames on a faster display.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // 255 lines of overclock each frame, asked in the NMI.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 4,
        default: true,
    },
];

/// Name of the JRA-PAT (Japan) English translation pack.
pub const JRAPAT_ENGLISH: &str = "JRA-PAT (Japan) English translation";

/// Name of the Super Mario Club (Japan) English translation pack.
pub const SMC_ENGLISH: &str = "Super Mario Club (Japan) English translation";

/// The option of the JRA-PAT pack: the translation itself (an aid's bit, read by no code).
const JRAPAT_OPTIONS: &[HackOption] = &[HackOption {
    key: "english",
    label: "English translation",
    label_fr: "Traduction anglaise",
    bit: 8,
    default: true,
}];

/// The options of the Super Mario Club pack: the translation, and the fast connection. The
/// cartridge plays its "Connecting" animation (bank 1 `$A131`, script `$A120`) through five
/// fixed steps, about 27 s, sized for the real network's connection (DDX-TP's second dial tone,
/// the exchange's polarity reversal), and waits for the connection at the fifth only; on a
/// connection made at once, the whole animation shows. The option goes from the first step to
/// the last as soon as the call is up (state 0 leads to `$85`, its next state 6).
const SMC_OPTIONS: &[HackOption] = &[
    HackOption {
        key: "english",
        label: "English translation",
        label_fr: "Traduction anglaise",
        bit: 8,
        default: true,
    },
    HackOption {
        key: "fast_connect",
        label: "Fast connection (no waiting animation)",
        label_fr: "Connexion rapide (sans l'animation d'attente)",
        bit: 9,
        default: true,
    },
];

/// The options of the Nova the Squirrel pack: its two testing aids.
const NOVA_OPTIONS: &[HackOption] = &[
    HackOption {
        key: "level_select",
        label: "Level select (every level open)",
        label_fr: "Sélection de niveau (tous les niveaux ouverts)",
        bit: 0,
        default: false,
    },
    // No damage (the pits still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
];

/// The options of the Mega Man 3 packs.
const MEGAMAN3_OPTIONS: &[HackOption] = &[
    // The common margin options: enemies (and Mega Man's weapons) in the margins (WIDE-PARITY).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No damage from an enemy's touch (pits and spikes still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($F9:$FC, Mega Man's fraction $0340) reported at the play loop's last call
    // ($CB3A, Rev 1 $CB72), a component of its own (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy that spawns in a margin dormant (drawn, not run) until it reaches the original
    // screen, as the hack always had it; off (the common default), it lives there at once.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The dormant enemies drawn in grey (`$5101 + 4n` / `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Mega Man's weapons kept to the original screen, as in the game: off by default, they fly
    // on into the margins and hit the enemies there (Mega Man's touch never).
    HackOption {
        key: "megaman_attacks_4_3",
        label: "Mega Man's attacks limited to 4:3",
        label_fr: "Attaques de Mega Man limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of the Chip 'n Dale Rescue Rangers (USA) widescreen patch (the common keys, bits
/// and defaults of the other packs).
const CHIPNDALE_OPTIONS: &[HackOption] = &[
    // A testing aid: Select in the pause ends the zone as its boss's fall does ($6D); the zone
    // is marked done, its scene and the map follow.
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: the zone ends)",
        label_fr: "Sélecteur de niveau (pause, puis Select : fin de la zone)",
        bit: 0,
        default: false,
    },
    // A testing aid, a component of the pack: no damage from enemies or hurting tiles (falling
    // still kills).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($3006 = 255): the game never runs late.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // An aid, a component of the pack: the camera across reported at the main loop's wait, with
    // Chip's x fraction when the screen moved with him.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The zone's enemies spawned, shown and living as far as the wide view's edges; off, the
    // original screen's edges (the background of the margins stays).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // An enemy that spawns in a margin asleep there (drawn, its routine not run) until it comes
    // onto the original screen.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (`$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // The thrown crates (and the other things the rangers throw) kept to the original screen,
    // as in the game; off, they fly on into the margins and hit the enemies there.
    HackOption {
        key: "chip_attacks_4_3",
        label: "Throws limited to 4:3",
        label_fr: "Lancers limités au 4:3",
        bit: 7,
        default: false,
    },
    // The flyers the game sends back in at the screen's right edge come in at the wide view's
    // edge; read at `$501D`.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },    // The reserve: 16 extra objects for the margins' enemies when the game's slots run short
    // (read at `$501D`).
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
    // Where the map has no screen (the shaft of zone A alone on its row, a zone's ends), the
    // margin goes on with the blocks of the screen the camera shows; off, those places stay
    // black. Read by the margin decoder alone (`crate::wide_decode::MARGIN_FILL_BIT`).
    HackOption {
        key: "margin_fill",
        label: "Fill the margins where the map has nothing",
        label_fr: "Remplir les marges là où la carte n'a rien",
        bit: crate::wide_decode::MARGIN_FILL_BIT,
        default: true,
    },
];

/// The options of the Contra pack (`contrawide`): the common margin options, the players' shots
/// kept to 4:3, the aids.
const CONTRA_OPTIONS: &[HackOption] = &[
    // The enemies in the margins: their 16-bit x, the level's list read ahead of the scroll, the
    // game's removal at the wide view's edges.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A testing aid: an enemy's touch or bullet kills no more (pits still do).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // A testing aid: Select in the pause ends the level ($3B, as when its boss falls); the game's
    // own end of the level follows, then the next level.
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next level)",
        label_fr: "Sélecteur de niveau (pause, puis Select : niveau suivant)",
        bit: 4,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($64:$65) reported after the frame's logic ($C0A0), a component of its own.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy of the level's list made in the right margin asleep (drawn, not run) until it
    // reaches the original screen.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (`$5101 + 4n` / `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // The players' shots kept to the original screen, as in the game.
    HackOption {
        key: "contra_attacks_4_3",
        label: "The players' shots limited to 4:3",
        label_fr: "Tirs des joueurs limités au 4:3",
        bit: 7,
        default: false,
    },
    // The soldiers the game runs in from the screen's edges come from the wide view's edges.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // Extra slots for the enemies of the margins: an enemy of the list made in a margin past the
    // two of the 16 slots kept for the game's own runs from 16 more in the extension's RAM; off,
    // it is made only while it leaves two free, else later, where the game makes it.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the Mega Man packs.
const MEGAMAN1_OPTIONS: &[HackOption] = &[
    // The common margin options: enemies (and Mega Man's weapons) in the margins (WIDE-PARITY).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A testing aid: no damage (pits and spikes still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($1B:$1A, Mega Man's fraction $04A0) reported at the main loop's wait (bank 5
    // $91C9), a component of its own (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy that spawns in a margin dormant (drawn, not run) until it reaches the original
    // screen, as the hack always had it; off (the common default), it lives there at once.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The dormant enemies drawn in grey (`$5101 + 4n` / `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Mega Man's weapons kept to the original screen, as in the game: off by default, they fly
    // on into the margins and hit the enemies there (Mega Man's touch never).
    HackOption {
        key: "megaman_attacks_4_3",
        label: "Mega Man's attacks limited to 4:3",
        label_fr: "Attaques de Mega Man limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of the Ghosts'n Goblins pack (the same bits as the Mega Man packs').
const GHOSTSNGOBLINS_OPTIONS: &[HackOption] = &[
    // The common margin options: the enemies show and act in the margins, as they do hidden
    // off the screen in the game (WIDE-NEW-GHOSTSNGOBLINS).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A testing aid: Arthur is never hit (pits and the timer still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // A testing aid: Select in a stage ends it ($BF, as when Arthur takes the key); the game's
    // own end of the stage follows, then the next one.
    HackOption {
        key: "level_select",
        label: "Level select (Select: next stage)",
        label_fr: "Sélecteur de niveau (Select : niveau suivant)",
        bit: 4,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255).
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($65:$64, its fraction $63) reported by the camera task, a component of its
    // own.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An object of the stage's list made ahead in the margin asleep (drawn, not run) until the
    // game would have made it or the original screen reaches it.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep objects drawn in grey (`$5101 + 4n` bit 0, per sprite page).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Arthur's weapons kept to the original screen, as in the game; off, they fly on into the
    // margins and hit the enemies there.
    HackOption {
        key: "arthur_attacks_4_3",
        label: "Arthur's attacks limited to 4:3",
        label_fr: "Attaques d'Arthur limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The flyers the game sends from past the screen's left edge sent from past the wide
    // picture's.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // Extra slots for the enemies of the margins: an object of the stage's list made ahead with
    // fewer than three of the sixteen enemy slots free runs from 16 more in the extension's RAM;
    // off, it is made only while three are free (the generators keep theirs).
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the `DuckTales` pack (the Mega Man packs' bits).
const DUCKTALES_OPTIONS: &[HackOption] = &[
    // The common margin options: the level's objects (and Scrooge's thrown rocks) in the margins.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A testing aid: no hit point lost (pits still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($F3:$F2, Scrooge's fraction $0670) reported at the gameplay loop's wait
    // ($DC26), a component of its own.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An object of the level list that spawns in a margin dormant (drawn, not run) until it
    // reaches the original screen or is hit.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The dormant enemies drawn in grey (`$5101 + 4n` / `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // The rocks and blocks Scrooge sends flying kept to the original screen, as in the game: off,
    // they fly on into the margins and hit the enemies there.
    HackOption {
        key: "scrooge_attacks_4_3",
        label: "Scrooge's attacks limited to 4:3",
        label_fr: "Attaques de Picsou limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The edge spawner's birds and bees made at the wide view's edges (`$501D` bit 0).
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // Spawns in the margins only while two of the game's 15 slots are free (the game passes an
    // entry it finds no slot for): the margins' entries wait for room (`$501D` bit 1).
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the DuckTales 2 (USA) patch (lot WIDE-NEW, the common keys and bits).
const DUCKTALES2_OPTIONS: &[HackOption] = &[
    // The objects spawn, live and go as far as the margins (off: the original's edges).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A testing aid: no damage (the damage routine `$F211` returns at once; pits still kill), a
    // component of its own.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($18:$17, Scrooge's fraction $95) reported at the gameplay loop's frame
    // ($C250), a component of its own.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy of the list that spawns in a margin asleep (its frame undone) until it comes
    // into the original's window.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (`$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // What Scrooge sends flying with his cane (rocks, chests: types `$8D` up, away from their
    // place) removed at the original's edges, as in the game; off, it flies on into the margins.
    HackOption {
        key: "scrooge_attacks_4_3",
        label: "Scrooge's attacks limited to 4:3",
        label_fr: "Attaques de Picsou limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The flyers the game makes just past the screen's edge made past the margin (`$501D`
    // bit 0).
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // An enemy of the list spawning in a margin takes a slot only while two are free (`$501D`
    // bit 1); the original's strip still spawns it at the screen's edge.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of both Mega Man 2 patches.
const MEGAMAN2_OPTIONS: &[HackOption] = &[
    // The common margin options (`enemies_in_margins` until 2026-12-23).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A testing aid: no damage, spikes harmless (pits still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($20:$1F, Mega Man's fraction $0480) reported at the frame's wait ($C087), a
    // component of its own (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy that spawns in a margin dormant (drawn, not run) until it reaches the original
    // screen, as the hack always had it; off (the common default), it lives there at once.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The dormant enemies drawn in grey (`$5101 + 4n` / `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Mega Man's weapons kept to the original screen, as in the game: off by default, they fly
    // on into the margins and hit the enemies there (Mega Man's touch never).
    HackOption {
        key: "megaman_attacks_4_3",
        label: "Mega Man's attacks limited to 4:3",
        label_fr: "Attaques de Mega Man limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of the Blaster Master (USA) pack: testing aids, off by default, the overclock and
/// the common margin options.
const BLASTERMASTER_OPTIONS: &[HackOption] = &[
    // Testing aids: a new game starts with the game's own area select (up / down, Start); no
    // damage (the player only).
    HackOption {
        key: "level_select",
        label: "Level select (at a new game)",
        label_fr: "Sélecteur de niveau (en début de partie)",
        bit: 0,
        default: false,
    },
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($1D:$1C, sixteenths of a pixel) reported at the game loop's frame wait
    // ($C3D5), a component of its own (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The common margin options: the enemies live and show in the margins (asleep there until
    // they reach the original screen, as the hack always had them, in grey).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // Off, an enemy that comes out in a margin is awake at once (its terrain read from the
    // area's map, its aim at the player in 16 bits).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Jason's shots kept to the original screen, as in the game; off, they fly on into the
    // margins and hit the enemies there.
    HackOption {
        key: "jason_attacks_4_3",
        label: "Jason's attacks limited to 4:3",
        label_fr: "Attaques de Jason limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The insects the generators make at the screen's edge made at the wide picture's.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // An enemy of the list past the game's spawn window takes one of the ten slots only when two
    // are free: the game marks an entry it finds no slot for as made.
    HackOption {
        key: "margin_reserve",
        label: "A slot kept for the game's enemies",
        label_fr: "Une case gardée pour les ennemis du jeu",
        bit: 9,
        default: true,
    },
];

/// The options of the Journey to Silius (USA) pack: a testing aid, off by default, the overclock
/// and the common margin options.
const JOURNEYTOSILIUS_OPTIONS: &[HackOption] = &[
    // A testing aid: Select in the pause (the game pauses on Select or Start) ends the stage
    // ($DB, the game's "stage cleared"); the next stage follows.
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next stage)",
        label_fr: "Sélecteur de niveau (pause, puis Select : niveau suivant)",
        bit: 0,
        default: false,
    },
    // A testing aid: Jay takes no damage (enemies, bosses, spikes; not the pits).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($30:$31 across, $32:$33 down, sixteenths of a pixel) reported after the frame's
    // camera move ($C0FB), a component of its own.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The common margin options: the enemies live and show in the margins, asleep there until
    // they reach the original screen, in grey.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // Off, an enemy in a margin is awake, its screen x held to the screen's edge for its AI.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Jay's shots kept to the original screen, as in the game; off, they fly on into the margins
    // and hit (and wake) the enemies there.
    HackOption {
        key: "jay_attacks_4_3",
        label: "Jay's attacks limited to 4:3",
        label_fr: "Attaques de Jay limitées au 4:3",
        bit: 7,
        default: false,
    },
    // Extra slots for the enemies of the margins: an enemy of the lists that finds no slot left
    // (one kept free for the game's own) runs from 16 more in the extension's RAM; off, a column
    // past the screen's edge spawns only when a slot stays free for the game's own.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the Japanese and European packs of Blaster Master: they start a game otherwise
/// (no level selector).
const BLASTERMASTER_OTHER_OPTIONS: &[HackOption] = &[
    // A testing aid: no damage (the player only).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
];

/// The options of the Metroid packs: testing aids, off by default, and the overclock.
const METROID_OPTIONS: &[HackOption] = &[
    // Testing aids: a new game starts in the area a direction held at START picks, as a
    // password starts one; no damage.
    HackOption {
        key: "level_select",
        label: "Level select (hold a direction at START: up Norfair, right Kraid, left Tourian, down Ridley)",
        label_fr: "Sélecteur de niveau (maintenir une direction sur START : haut Norfair, droite Kraid, gauche Tourian, bas Ridley)",
        bit: 0,
        default: false,
    },
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera across reported from the game's RAM (the screen's left room and the scroll).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The enemies shown, living and previewed within the margins; off, the original screen's.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // A room's enemy asleep in a margin (drawn in its resting pose, not run) until it reaches the
    // original screen: off by default, as the common default of the options window, which every
    // pack follows (owner, 2026-12-22).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies and the previews drawn in grey (`$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Samus' shots kept to the original screen, as in the game: off by default, they fly on
    // within the margins (the game's own test of the margins) and hit the enemies there.
    HackOption {
        key: "samus_attacks_4_3",
        label: "Samus' attacks limited to 4:3",
        label_fr: "Attaques de Samus limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of the Final Fantasy packs: the overclock and the smooth scrolling.
const FINAL_FANTASY_OPTIONS: &[HackOption] = &[
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 0,
        default: true,
    },
    // The camera of the world map ($27:$35 across, $28:$36 down) and of a standard map
    // ($29:$35, $2A:$36) reported at the map loops' waits for the NMI ($C0D7, $C8B6), a
    // component of its own (WIDE-PARITY); whole pixels, the game has no fraction.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
];

/// The options of the Adventure Island packs: testing aids, off by default, the overclock, the
/// smooth scrolling and the margins' options.
const ADVENTURE_ISLAND_OPTIONS: &[HackOption] = &[
    // Testing aids: Select on the title screen goes through every round; no injury from
    // the enemies (falls, the water and hunger still kill).
    HackOption {
        key: "level_select",
        label: "Level select (Select on the title screen)",
        label_fr: "Sélecteur de niveau (Select sur l'écran titre)",
        bit: 0,
        default: false,
    },
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera (the screen's left edge $3A:$06, Higgins' fraction $0574 while the screen
    // follows him) reported at the main loop's wait ($80D7), a component of its own
    // (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The objects shown, living and previewed within the margins; off, the original screen's.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // The objects of the round's lists shown still (previews) in the right margin until the game
    // creates them, as the hack always had it; off, the game creates them at the wide view's
    // edge and they live there.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The previews drawn in grey (`$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Higgins' axes and fires as far as the game takes them; off, they reach the wide view's
    // edges and hit the enemies of the left margin.
    HackOption {
        key: "higgins_attacks_4_3",
        label: "Higgins' attacks limited to 4:3",
        label_fr: "Attaques de Higgins limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of the Kiddy Sun in Fantasia pack: its title screen is its own (no level selector);
/// the rest as the other Adventure Island packs.
const ADVENTURE_ISLAND_KIDDY_SUN_OPTIONS: &[HackOption] = &[
    // A testing aid: no injury from the enemies (falls, the water and hunger still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera (the screen's left edge $3A:$06, Higgins' fraction $0574 while the screen
    // follows him) reported at the main loop's wait ($80D7), a component of its own
    // (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The objects shown, living and previewed within the margins; off, the original screen's.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // The objects of the round's lists shown still (previews) in the right margin until the game
    // creates them, as the hack always had it; off, the game creates them at the wide view's
    // edge and they live there.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The previews drawn in grey (`$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Higgins' axes and fires as far as the game takes them; off, they reach the wide view's
    // edges and hit the enemies of the left margin.
    HackOption {
        key: "higgins_attacks_4_3",
        label: "Higgins' attacks limited to 4:3",
        label_fr: "Attaques de Higgins limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of the Excitebike packs: the riders (the game's rivals, its only "enemies") in the
/// margins, made at the wide edges, asleep and grey past the game's own places, the overclock and
/// the smooth scrolling (WIDE-PARITY). The player never leaves the original screen and hits
/// nothing: no `<hero>_attacks_4_3`; no damage nor lives, a track select of its own: no
/// `invincible` nor `level_select`; 3 rival slots, nothing kept outside them: no reserve.
const EXCITEBIKE_OPTIONS: &[HackOption] = &[
    // Off, the riders hide past the screen and the game makes and removes them at its places.
    HackOption {
        key: "margin_enemies",
        label: "Riders in the margins",
        label_fr: "Pilotes dans les marges",
        bit: 0,
        default: true,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($4D:$12, the player's fraction $0394) reported at the race's camera move
    // ($DA3B), a component of its own.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A rider past the game's own places (made at a wide edge, or gone on past where the game
    // removes it) drawn, not run, its state held, until it comes back between them.
    HackOption {
        key: "margin_freeze",
        label: "Riders asleep in the margins",
        label_fr: "Pilotes figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep riders drawn in grey (`$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep riders in grey",
        label_fr: "Pilotes figés en gris",
        bit: 6,
        default: false,
    },
    // The riders the game makes 96 pixels left of the screen or 64 right of it made at the wide
    // view's edges when those are farther; read at `$501D`.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
];

/// The options of the Ninja Gaiden III packs: the enemies in the margins, the overclock, and two
/// testing aids, off by default, components of their own (at each build's own places).
const NG3_OPTIONS: &[HackOption] = &[
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // Select during play goes on from the next checkpoint, as after a death but without it.
    HackOption {
        key: "level_select",
        label: "Level select (Select: next checkpoint)",
        label_fr: "Sélecteur de niveau (Select : point de reprise suivant)",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // No damage (Ryu's life stays; pits and the timer still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 3,
        default: false,
    },
    // The camera ($DC:$DB and its fraction $DA) reported at the main loop's wait (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 4,
        default: false,
    },
    // The dormant objects of the margins, and the previews, drawn in grey (`$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 5,
        default: false,
    },
    // Ryu's sword and weapons kept to the original screen, as in the game: off by default, they
    // hit what is in the margins (an object hit there wakes).
    HackOption {
        key: "ryu_attacks_4_3",
        label: "Ryu's attacks limited to 4:3",
        label_fr: "Attaques de Ryu limitées au 4:3",
        bit: 6,
        default: false,
    },
    // The objects outside the original screen dormant: off by default, as the common default of
    // the options window, which every pack follows (owner, 2026-12-22); off, they live in the
    // margins, their collisions with the background read from the area's layout.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 7,
        default: false,
    },
    // With the objects awake, the second list's objects made ahead in the hack's reserve (its
    // own RAM, not the game's slots) where they live; off, shown still there (the previews) until
    // the game makes them; read at `$501D` bit 1.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the Shadow of the Ninja (USA) pack (lot WIDE-NEW): Kirby's margin options and
/// the aids, the same bits as the Mega Man packs where they have them.
const SHADOW_OF_THE_NINJA_OPTIONS: &[HackOption] = &[
    // A testing aid: Select in the pause starts the next part of the game ($40 + 1, its first
    // state as a password starts it).
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next part)",
        label_fr: "Sélecteur de niveau (pause, puis Select : partie suivante)",
        bit: 4,
        default: false,
    },
    // Off: the objects keep the game's window (the background stays wide).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A component of its own: the damage routines take nothing from the ninja's life (falling
    // past the screen still costs some).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // 255 lines of overclock instead of 64 ($5006): no lag frame.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($37:$36, 16ths of a pixel) reported as the frame's scroll is made from it.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy outside the game's own window (64 pixels each side of the screen) drawn only, its
    // behaviour and collisions waiting for it to come in, where the game would have made it.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (`$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // The ninja's attacks kept to the original screen, as in the game.
    HackOption {
        key: "ninja_attacks_4_3",
        label: "The ninja's attacks limited to 4:3",
        label_fr: "Attaques du ninja limitées au 4:3",
        bit: 7,
        default: false,
    },
    // An enemy made in a margin needs two free slots: one stays for the game's own.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the Batman - The Video Game pack (lot WIDE-NEW-BATMAN): the common margin
/// options, the overclock, and two aids, components of their own.
const BATMAN_OPTIONS: &[HackOption] = &[
    // Off, the objects show and live where the original screen has them (the background still
    // widens).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // A testing aid, a component of its own: no hit takes Batman's life (pits still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255, ended at the main loop's wait); off, the
    // hack's 32 lines.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($DA:$DB) reported once the scroll is done ($DD86), a component of its own.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // A testing aid, a component of its own: Start in the pause (Select) ends it and goes on
    // to the next area.
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Start: next area)",
        label_fr: "Sélecteur de niveau (pause, puis Start : zone suivante)",
        bit: 4,
        default: false,
    },
    // An enemy of the list outside the original window (64 pixels past the 4:3 screen) drawn,
    // not run, until it comes back within it.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (`$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Batman's weapons kept to the original screen, as in the game; off, they fly on into the
    // margins.
    HackOption {
        key: "batman_attacks_4_3",
        label: "Batman's attacks limited to 4:3",
        label_fr: "Attaques de Batman limitées au 4:3",
        bit: 7,
        default: false,
    },
    // An entry of the enemy list made in a margin only while two of the six enemy slots are free,
    // so that the margins never take the last one from an enemy of the original window; read at
    // `$501D` bit 1.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the Jackie Chan's Action Kung Fu pack, the bits of the other packs.
const JACKIECHAN_OPTIONS: &[HackOption] = &[
    // The objects in the margins: the game's removal bounds 64 pixels past the wide view, the
    // section's enemies made at its edges; off, the objects as the original.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No damage (the damage routine adds 0 to the life; pits still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // A testing aid: Select in the pause goes to the next scene, as the game's end of a scene
    // does ($C5 + 1, the scene's load).
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: next scene)",
        label_fr: "Sélecteur de niveau (pause, puis Select : scène suivante)",
        bit: 4,
        default: false,
    },
    // Nearly a frame more of CPU time ($3006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($7A:$62) reported after the frame's logic (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The enemies made ahead asleep (drawn, not run) until where the game would make them.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (`$3101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Jackie's attacks kept to the original screen, as in the game.
    HackOption {
        key: "jackie_attacks_4_3",
        label: "Jackie's attacks limited to 4:3",
        label_fr: "Attaques de Jackie limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The pass ahead takes a slot only when two of the nine enemy slots are free (`$301D` bit 1).
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the Super Mario Bros. packs: testing aids, off by default, and the overclock.
const SMB1_OPTIONS: &[HackOption] = &[
    // Testing aids: B on the title screen goes through every level; Mario never hurt (falls and
    // the timer still kill).
    HackOption {
        key: "level_select",
        label: "Level select (B on the title screen)",
        label_fr: "Sélecteur de niveau (B sur l'écran titre)",
        bit: 0,
        default: false,
    },
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The playfield slid by the camera the pack reports (`wide_smooth`, after the game's
    // ScrollHandler), Kirby's key and bit: the left edge of the screen, Mario's x fraction when
    // the screen moved with him.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The enemies, platforms and firebars in the margins: the reserve, the previews and their
    // sprites there (Kirby's key and bit, so the common setting reaches them). Off, every hook
    // runs the game's own code and only the background fills the margins.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // The enemies of the right margin: off (by default, as Kirby's), created ahead in the
    // pack's reserve, where they play until the game's slots take them where the game would
    // create them; on, shown still until the game creates them (the previews).
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies (the previews of the right margin) drawn in grey, Kirby's key and bit:
    // their sprites of the second page flagged (`$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // The objects the game makes at its screen's edge (the water generator's Cheep Cheeps, a
    // frenzy's Bullet Bills, Bowser's flames) made at the wide picture's edge, so that they come
    // from outside it (off: the game's place, 32 pixels past the 4:3 edge, inside the margin).
    // Bit 8, read at `$501D` (the ROM's eight bits of `$500A` all taken): a widescreen option,
    // its hooks (`$C5D8`, `$C6A1`) among the enemies of the margins, the code choosing.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // Mario's attacks (the shells he kicks) kept to the original screen as in the game: off (by
    // default, as Kirby's), a shell hits the enemies of the margins too (the game's own reaction,
    // its points and chain).
    HackOption {
        key: "mario_attacks_4_3",
        label: "Mario's attacks limited to 4:3",
        label_fr: "Attaques de Mario limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of the Super Mario Bros. 3 packs: testing aids, off by default (components of
/// their own, without code), and the overclock.
const SMB3_OPTIONS: &[HackOption] = &[
    // Testing aids: B on the 1P/2P menu opens the game's own debug menu (Up/Down: the world);
    // Mario never hurt (pits still kill).
    HackOption {
        key: "level_select",
        label: "Level select (B on the 1P/2P menu)",
        label_fr: "Sélecteur de niveau (B sur le menu 1P/2P)",
        bit: 0,
        default: false,
    },
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The enemies created and deleted as far out as the margin (Kirby's key and bit); off, the
    // game's own limits.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // The camera reported from the game's RAM, with Mario's fraction when the screen follows him
    // (a component of the pack of its own).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The enemies the pass ahead made asleep (the game's halted action: drawn, not run) until
    // they come into the game's own window or near Mario: off by default, as Kirby's.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (the console page's flags, `$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Mario's fireballs and hammers kept to the game's screen, as in the game: off by default (as
    // SMB1's key), they fly to the wide view's edges and hit the margins' enemies.
    HackOption {
        key: "mario_attacks_4_3",
        label: "Mario's attacks limited to 4:3",
        label_fr: "Attaques de Mario limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The Spike Cheeps and Parabeetles made at the wide view's edges; read at `$501D`.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // The game's five slots for the level's enemies: the wide view's column takes one only when
    // two are free, so that an enemy of the game's own column always finds one, as in the game
    // (no extra slots: an object's state spans too many tables); read at `$501D`.
    HackOption {
        key: "margin_reserve",
        label: "A slot kept for the game's enemies",
        label_fr: "Une case gardée pour les ennemis du jeu",
        bit: 9,
        default: true,
    },
    // With margin_freeze: the asleep enemies take none of the game's five slots, a frozen picture
    // in the second sprite page until the game's own column, where it is given back to the game
    // (made there if the game finds a slot, as in the game; else it disappears). Read at `$501D`.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot",
        label_fr: "Ennemis figés sans case",
        bit: 10,
        default: false,
    },
];

/// The options of the Super Mario Bros. 3Mix patch: SMB3's (the same hack at 3Mix's places, the same
/// bits), the level select 3Mix's own (SMB3's way in, the title's dead A+B test, is not in 3Mix).
const SMB3MIX_OPTIONS: &[HackOption] = &[
    // A testing aid: Select on the player screen picks the world a new game starts in (the byte
    // 3Mix's new game reads, `$03C1`, left of its debug menu).
    HackOption {
        key: "level_select",
        label: "Level select (Select on the player screen: the start world)",
        label_fr: "Sélecteur de niveau (Select sur l'écran des joueurs : le monde de départ)",
        bit: 0,
        default: false,
    },
    // A testing aid (its own component): the hurt test's `ORA Player_DebugNoHit` (bank 0 `$DBDC`)
    // made `ORA #1`; pits still kill.
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // The overclock (`$5006` = 255) set at the frame's end (`wide_settings`): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The level's objects made and deleted as far out as the margin (the creation pass ahead at
    // bank 5 `$B6F0`/`$B6FA`/`$B746`, the deletion limits at bank 0 `$D5D8`/`$D5E7`); 3Mix's
    // commands `$D3-$D9` wait for the game's column.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // The camera reported at the frame's end (bank 62 `$9547`, its own component).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The enemies the pass ahead made run the game's halted action (bank 0 `$D6D5`) until the
    // game's own window or Mario comes near.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // Their sprites' grey flag (`$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Off, Mario's fireballs (bank 27 `$BB0A`) and hammers (3Mix's 16-bit test, `$BACE`) fly
    // to the wide view's edges and hit the margins' enemies (bank 27 `$BE0B`).
    HackOption {
        key: "mario_attacks_4_3",
        label: "Mario's attacks limited to 4:3",
        label_fr: "Attaques de Mario limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The Spike Cheeps (bank 5 `$BB99`) and Parabeetles (`$BC04`) made at the wide view's edges;
    // read at `$501D`.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // The pass ahead takes a slot of 0-4 only when two are free (bank 5 `$B802`); read at `$501D`.
    HackOption {
        key: "margin_reserve",
        label: "A slot kept for the game's enemies",
        label_fr: "Une case gardée pour les ennemis du jeu",
        bit: 9,
        default: true,
    },
    // With margin_freeze: the asleep walkers, hoppers, Bros and Piranhas are frozen pictures in
    // the second sprite page, given back to the game at its own column; read at `$501D`.
    HackOption {
        key: "margin_freeze_slotless",
        label: "Asleep enemies take no slot",
        label_fr: "Ennemis figés sans case",
        bit: 10,
        default: false,
    },
];

/// The options of both Mega Man 4 patches, the same hack built for each, and of the Mega Man 5 and 6
/// ones: a testing aid, off by default, and the overclock.
const MEGAMAN4_OPTIONS: &[HackOption] = &[
    // The common margin options: enemies (and Mega Man's weapons) in the margins (WIDE-PARITY).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No damage from an enemy's touch (pits and spikes still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($F9:$FC, Mega Man's fraction $0318) reported at the main loop's wait ($C7C6),
    // a component of its own (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy that spawns in a margin dormant (drawn, not run) until it reaches the original
    // screen, as the hack always had it; off (the common default), it lives there at once.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The dormant enemies drawn in grey (`$5101 + 4n` / `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Mega Man's weapons kept to the original screen, as in the game: off by default, they fly
    // on into the margins and hit the enemies there (Mega Man's touch never).
    HackOption {
        key: "megaman_attacks_4_3",
        label: "Mega Man's attacks limited to 4:3",
        label_fr: "Attaques de Mega Man limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of both Mega Man 5 packs (the layout of Mega Man 2's).
const MEGAMAN5_OPTIONS: &[HackOption] = &[
    // The common margin options: enemies (and Mega Man's weapons) in the margins (WIDE-PARITY).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No damage from an enemy's touch (pits and spikes still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($F9:$FC, Mega Man's fraction $0318) reported at the play loop's wait ($DF47,
    // Europe $DF45), a component of its own (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy that spawns in a margin dormant (drawn, not run) until it reaches the original
    // screen, as the hack always had it; off (the common default), it lives there at once.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The dormant enemies drawn in grey (`$5101 + 4n` / `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Mega Man's weapons kept to the original screen, as in the game: off by default, they fly
    // on into the margins and hit the enemies there (Mega Man's touch never).
    HackOption {
        key: "megaman_attacks_4_3",
        label: "Mega Man's attacks limited to 4:3",
        label_fr: "Attaques de Mega Man limitées au 4:3",
        bit: 7,
        default: false,
    },
];

/// The options of both Mega Man 6 packs (USA, Rockman 6 Japan).
const MEGAMAN6_OPTIONS: &[HackOption] = &[
    // The common margin options: enemies (and Mega Man's weapons) in the margins (WIDE-PARITY).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No damage from an enemy's touch (pits and spikes still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($57:$56, Mega Man's fraction $049D) reported at the scheduler's wait ($C57D),
    // a component of its own (WIDE-PARITY).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An enemy that spawns in a margin dormant (drawn, not run) until it reaches the original
    // screen, as the hack always had it; off (the common default), it lives there at once.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The dormant enemies drawn in grey (`$5101 + 4n` / `$5401 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // Mega Man's weapons kept to the original screen, as in the game: off by default, they fly
    // on into the margins and hit the enemies there (Mega Man's touch never).
    HackOption {
        key: "megaman_attacks_4_3",
        label: "Mega Man's attacks limited to 4:3",
        label_fr: "Attaques de Mega Man limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The reserve (8 entries out of the game's slots): asleep enemies wait there; awake, the
    // farthest margin enemy sleeps there when a spawn finds the 14 slots full. Read at `$501D`
    // bit 1.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of the Shatterhand pack (lot WIDE-NEW): the common margin options, the aids and
/// the overclock, on Mega Man's bits.
const SHATTERHAND_OPTIONS: &[HackOption] = &[
    // The objects kept as far as 64 pixels past the wide view's edges, the stage's enemies made
    // around it (off: the game's window, 64 pixels past the original edges).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 0,
        default: true,
    },
    // No damage from an enemy (bank 8 $83B0: the hit takes 0 from the life $05C5; pits still
    // kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // A testing aid: Select in the pause sends the game to its stage select, as after a stage
    // ($02 = $16); any stage can be picked there.
    HackOption {
        key: "level_select",
        label: "Level select (pause, then Select: stage select)",
        label_fr: "Sélecteur de niveau (pause, puis Select : choix du stage)",
        bit: 4,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera ($31:$30, 12.4: pixels and the fraction) reported at the main loop's wait
    // ($FE79), a component of its own.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // An object past the game's window (64 pixels past an original edge) asleep: drawn, its
    // behaviour skipped, until it is back in the window; off, it lives in the margins.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep objects drawn in grey (`$3101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // The player's shots (the `$0700` objects) removed at the original screen's sides, as in the
    // game; off, they fly on through the margins and hit what is awake there.
    HackOption {
        key: "shatterhand_attacks_4_3",
        label: "Shatterhand's attacks limited to 4:3",
        label_fr: "Attaques de Shatterhand limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The objects that wrap round the screen (bank 3 `$A19A`: past one side, back on the other)
    // wrap round the wide view, awake; read at `$501D` bit 0.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // The reserve: 16 extra objects for the margins' enemies when the game's 12 slots run short
    // (read at `$501D`).
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options of both Castlevania patches, the same hack built for each: testing aids, off by
/// default, and the overclock.
const CASTLEVANIA_OPTIONS: &[HackOption] = &[
    // Select in a stage: the next stage (after the last, the first).
    HackOption {
        key: "level_select",
        label: "Level select (Select: next stage)",
        label_fr: "Sélecteur de niveau (Select : stage suivant)",
        bit: 0,
        default: false,
    },
    // Simon never hurt (pits still kill).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time ($5006 = 255): no lag frames.
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Sans ralentissements",
        bit: 2,
        default: true,
    },
    // The camera reported from the game's RAM ($2F:$2E, after the frame's work).
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The objects followed and kept as far as the margins (Kirby's key); off, the game's bounds
    // (64 pixels past the edges for the 9-bit ones), the margins still showing what it keeps.
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // Simon's weapons kept from the margins, as before this option: off by default, a dagger or
    // an axe hits the enemies there (the game's test, its distance in 16 bits; never the whip or
    // Simon's contact).
    HackOption {
        key: "simon_attacks_4_3",
        label: "Simon's attacks limited to 4:3",
        label_fr: "Attaques de Simon limitées au 4:3",
        bit: 7,
        default: false,
    },
    // The spawners' enemies (zombies, bats, Medusa heads...) made at the margins' edges instead of
    // the screen's; read at `$501D`.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
];

impl BuiltinPatch {
    /// The option bits with every option as it is by default (the low byte: `$500A`).
    #[must_use]
    pub fn default_options(&self) -> u16 {
        self.options
            .iter()
            .filter(|option| option.default)
            .fold(0, |bits, option| bits | (1 << (option.bit & 15)))
    }

    /// Whether option `key` is an aid of the patch's hack pack: a component of its own, applied
    /// with or without the advanced mode.
    #[must_use]
    pub fn is_aid(&self, key: &str) -> bool {
        // A widescreen option (bits 0 and 5-10: the margins' enemies and what goes with them)
        // stays one even when its pack applies its hooks as a component, so that they cost
        // nothing while it is off (Blades of Steel, Super Dodge Ball): it is shown with the
        // widescreen's options and turned on with it, not among the aids.
        if self
            .options
            .iter()
            .any(|option| option.key == key && option.is_widescreen())
        {
            return false;
        }
        crate::hack_pack::HackPack::read(self.bps).is_some_and(|pack| pack.component(key).is_some())
    }

    /// How the game's states stand against the hack: the states section of its pack (none for
    /// a BPS patch).
    #[must_use]
    pub fn states(&self) -> crate::hack_pack::States {
        crate::hack_pack::HackPack::read(self.bps)
            .map(|pack| pack.states)
            .unwrap_or_default()
    }

    /// The patch's version: the CRC-32 of the ROM data it produces, which any change to the
    /// hack changes (read from the BPS footer); for a hack pack, the pack's CRC-32.
    #[must_use]
    pub fn version(&self) -> u32 {
        if crate::hack_pack::is_pack(self.bps) {
            // The hack only: a states section added later leaves the states made before valid.
            return crc32(crate::hack_pack::HackPack::hack_bytes(self.bps));
        }
        self.bps
            .len()
            .checked_sub(8)
            .and_then(|at| self.bps.get(at..at + 4))
            .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
            .map_or(0, u32::from_le_bytes)
    }
}

/// The options of the Super Mario Bros. 2 (USA) widescreen patch.
const SMB2_OPTIONS: &[HackOption] = &[
    // A testing aid (a component of the pack): Select on the character select screen goes on
    // to the next level (after 7-2, 1-1), the world box showing it.
    HackOption {
        key: "level_select",
        label: "Level select (Select on the character screen: next level)",
        label_fr: "Sélecteur de niveau (Select sur l'écran des personnages : niveau suivant)",
        bit: 0,
        default: false,
    },
    // A testing aid, a component of the pack: the player is never hurt (falling still kills).
    HackOption {
        key: "invincible",
        label: "Invincible",
        label_fr: "Invincible",
        bit: 1,
        default: false,
    },
    // Nearly a frame more of CPU time a frame, so that the game never runs late (Kirby's key and
    // bit, so the common setting reaches it).
    HackOption {
        key: "no_slowdown",
        label: "No slowdown",
        label_fr: "Pas de ralentissements",
        bit: 2,
        default: true,
    },
    // An aid, a component of the pack: the camera of each picture reported (the screen's left
    // edge, the player's fraction when the screen moved with him), Kirby's key and bit.
    HackOption {
        key: "smooth_scroll",
        label: "Smooth scrolling (from game RAM)",
        label_fr: "Défilement lissé (RAM du jeu)",
        bit: 3,
        default: false,
    },
    // The enemies spawned and despawned as far as the wide view's edges, where they play (the
    // game's collisions are 16-bit); off, the game's own bounds (Kirby's key and bit).
    HackOption {
        key: "margin_enemies",
        label: "Enemies in the margins",
        label_fr: "Ennemis dans les marges",
        bit: 4,
        default: true,
    },
    // The enemies of the right margin, created past the game's own column, asleep there (drawn,
    // not run) until it reaches them: off by default, as Kirby's.
    HackOption {
        key: "margin_freeze",
        label: "Enemies asleep in the margins",
        label_fr: "Ennemis figés dans les marges",
        bit: 5,
        default: false,
    },
    // The asleep enemies drawn in grey (the console page's flags, `$5101 + 4n` bit 0).
    HackOption {
        key: "margin_freeze_tint",
        label: "Asleep enemies in grey",
        label_fr: "Ennemis figés en gris",
        bit: 6,
        default: false,
    },
    // What the player throws kept to the game's own bounds (48 pixels past the screen's edges):
    // off by default, as Kirby's, a vegetable reaches the margins' enemies.
    HackOption {
        key: "smb2_attacks_4_3",
        label: "Throws limited to 4:3",
        label_fr: "Lancers limités au 4:3",
        bit: 7,
        default: false,
    },
    // The swarms' enemies (Albatoss, Beezo) made at the wide view's edges; read at `$501D`.
    HackOption {
        key: "margin_edge_spawns",
        label: "Enemy generators pushed to the widescreen edge",
        label_fr: "Générateurs d'ennemis repoussés au bord de l'écran élargi",
        bit: 8,
        default: true,
    },
    // Extra slots for the margins' enemies: past the game's five spawning slots, kept in the
    // pack's reserve and run one at a time in a free slot of the game's other four; read at
    // `$501D`. Off, an enemy the wide column finds no slot for is made where the game makes it.
    HackOption {
        key: "margin_reserve",
        label: "Extra slots for the margins' enemies",
        label_fr: "Cases en plus pour les ennemis des marges",
        bit: 9,
        default: true,
    },
];

/// The options several packs share, whose default the application's options window and the
/// libretro core's options set for all of them (lot REWRITE-UI, owner, 2026-11-18): each key
/// with the value the packs give it.
pub const COMMON_OPTIONS: [(&str, bool); 7] = [
    ("no_slowdown", true),
    ("invincible", false),
    ("level_select", false),
    // Kirby's margin behaviour, meant for other games too (owner, 2026-11-18). The enemies of
    // the margins move by default, none asleep (owner, 2026-12-31).
    ("margin_enemies", true),
    ("margin_freeze", false),
    ("margin_freeze_tint", false),
    // The objects a game makes at its screen's edge made at the wide picture's edge (owner,
    // 2026-12-21: for every widescreen hack, as each one gets it).
    ("margin_edge_spawns", true),
];

/// An option of a built-in patch: bit `bit` of the extension's `$500A`, which the ROM reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HackOption {
    /// Stable key, kept in the host's settings.
    pub key: &'static str,
    /// Its label in English and in French.
    pub label: &'static str,
    pub label_fr: &'static str,
    /// Its bit: 0-7 the bit of `$500A` the ROM reads, 8-15 the bit of `$501D`; an aid's (a
    /// component of the pack, its hooks applied or not) any of them.
    pub bit: u8,
    /// Whether it is on until the player says otherwise.
    pub default: bool,
}

impl HackOption {
    /// Whether the option belongs to the widescreen rather than being an aid: shown with the
    /// widescreen's options, its pack component (if any) applied only while the widescreen runs.
    /// Bits 0 and 5-10 are the margins' enemies and what goes with them; "No slowdown" is the
    /// widescreen's too whatever its bit (owner's rule of 2026-10-30: the overclock is what the
    /// widescreen needs to run the game right), although the packs of the widescreen series
    /// apply it as a component of its own (owner's report, Bionic Commando, 2026-12-29: it showed
    /// among the hacks).
    #[must_use]
    pub fn is_widescreen(&self) -> bool {
        const WIDESCREEN_BITS: u16 = 1 | (0x3F << 5);
        // The testing aids are never the widescreen's, whatever bit their pack gave them: the
        // level select sits on bit 0 in most packs, and was shown with the widescreen's options
        // and held off while it did not run (owner, 2026-12-31).
        if AID_KEYS.contains(&self.key) || OWN_PACK_KEYS.contains(&self.key) {
            return false;
        }
        WIDESCREEN_BITS & (1 << (self.bit & 15)) != 0 || self.key == "no_slowdown"
    }
}

/// The keys of the testing aids, which work with or without the widescreen.
const AID_KEYS: [&str; 3] = ["level_select", "invincible", "smooth_scroll"];

/// The keys of the components of packs that have no widescreen (the Famicom Network System
/// translations: JRA-PAT, Super Mario Club), which sit on bits the widescreen options use: they
/// were shown with the widescreen's options and held off while no widescreen ran, so the
/// translation never applied (owner, 2027-01-01).
const OWN_PACK_KEYS: [&str; 2] = ["english", "fast_connect"];

#[cfg(test)]
mod aid_key_tests {
    use super::patches;

    #[test]
    fn the_testing_aids_are_never_widescreen_options() {
        let mut level_selects = 0;
        for patch in patches() {
            for option in patch.options {
                if super::AID_KEYS.contains(&option.key) {
                    assert!(!option.is_widescreen(), "{} {}", patch.name, option.key);
                    level_selects += usize::from(option.key == "level_select" && option.bit == 0);
                }
            }
        }
        // The packs whose level select is on bit 0 (SMB1, SMB3, Castlevania...).
        assert!(level_selects > 0);
    }

    #[test]
    fn the_translations_apply_without_the_widescreen() {
        for name in [super::JRAPAT_ENGLISH, super::SMC_ENGLISH] {
            let patch = super::by_name(name).expect(name);
            for option in patch.options {
                assert!(!option.is_widescreen(), "{name} {}", option.key);
                assert!(patch.is_aid(option.key), "{name} {}", option.key);
            }
        }
    }
}

/// A ROM image with the built-in patch it matched applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchedRom {
    /// The patched image, iNES header included when the original had one.
    pub image: Vec<u8>,
    /// The patch's name.
    pub name: &'static str,
    /// The code of a hack pack, which the extension's PRG window shows; empty for a BPS patch.
    pub code: &'static [u8],
}

/// Size of an iNES header.
const HEADER_SIZE: usize = 16;

/// The patches whose bytes are there: the catalogue's built-in ones, and those whose pack file
/// was found (see [`crate::pack_files`]), in the catalogue's order. Built once, on first use.
///
/// While a game brought its own pack ([`set_packed_pack`]), that pack stands in its catalogue
/// entry's place: everything that reads the patches sees it, with nothing else to change. Without
/// one, the only cost is the reading of an atomic flag.
#[must_use]
pub fn patches() -> &'static [BuiltinPatch] {
    if PACKED_ACTIVE.load(std::sync::atomic::Ordering::Acquire) {
        if let Some(patches) = PACKED.read().ok().and_then(|slot| *slot) {
            return patches;
        }
    }
    base_patches()
}

/// Whether [`PACKED`] holds a list (read before its lock, so that the usual case takes none).
static PACKED_ACTIVE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The patches with a game's own pack in its entry's place.
static PACKED: std::sync::RwLock<Option<&'static [BuiltinPatch]>> = std::sync::RwLock::new(None);
/// The lists made so far, by entry and pack CRC: opening the same archive again makes no new one.
static PACKED_MADE: std::sync::Mutex<Vec<(usize, u32, &'static [BuiltinPatch])>> =
    std::sync::Mutex::new(Vec::new());

/// A game brought its own hack pack (a `.zxpk` in its archive, owner request): `bytes`, named
/// `file_name`, takes the place of the pack of the catalogue entry it is for until
/// [`clear_packed_pack`] or another call. That entry is the one of the same pack file name, else
/// the one made for `image` (by its CRC or the signatures of its pack), else the one whose pack
/// has the same name inside. A pack carries the hack's code and hooks only: its boot settings
/// come from the catalogue, so a pack of a game it does not know cannot be applied.
///
/// # Errors
/// What to tell the player: the bytes are not a hack pack, or no entry is made for it.
pub fn set_packed_pack(
    file_name: &str,
    bytes: &[u8],
    image: &[u8],
) -> Result<&'static str, String> {
    clear_packed_pack();
    if !crate::hack_pack::is_pack(bytes) {
        return Err(format!("{file_name}: not a Zaxnes hack pack"));
    }
    let crc = crc32(bytes);
    let mut made = PACKED_MADE.lock().map_err(|_| "packs".to_owned())?;
    // The bytes are kept for the program's life, as the packs of the folder are: once per pack.
    let bps: &'static [u8] = made
        .iter()
        .find(|(_, sum, _)| *sum == crc)
        .and_then(|(at, _, list)| list.iter().find(|patch| patch.name == CATALOGUE[*at].name))
        .map_or_else(
            || &*Box::leak(bytes.to_vec().into_boxed_slice()),
            |patch| patch.bps,
        );
    let pack = crate::hack_pack::HackPack::read(bps)
        .ok_or_else(|| format!("{file_name}: not a Zaxnes hack pack"))?;
    let by_file = CATALOGUE.iter().position(|patch| {
        !patch.pack_file.is_empty() && patch.pack_file.eq_ignore_ascii_case(file_name)
    });
    let by_rom = || {
        patch_for(image)
            .and_then(|found| CATALOGUE.iter().position(|patch| patch.name == found.name))
    };
    let by_name = || {
        base_patches().iter().find_map(|patch| {
            let known = crate::hack_pack::HackPack::read(patch.bps)?;
            (known.name == pack.name)
                .then(|| CATALOGUE.iter().position(|entry| entry.name == patch.name))
                .flatten()
        })
    };
    let index = by_file
        .or_else(by_rom)
        .or_else(by_name)
        .ok_or_else(|| format!("{file_name}: no game of the catalogue is made for this pack"))?;
    let list =
        if let Some((_, _, list)) = made.iter().find(|(at, sum, _)| *at == index && *sum == crc) {
            *list
        } else {
            let list: Vec<BuiltinPatch> = CATALOGUE
                .iter()
                .enumerate()
                .filter_map(|(at, patch)| {
                    if at == index {
                        return Some(BuiltinPatch { bps, ..*patch });
                    }
                    base_patches()
                        .iter()
                        .find(|kept| kept.name == patch.name)
                        .copied()
                })
                .collect();
            let list: &'static [BuiltinPatch] = Box::leak(list.into_boxed_slice());
            made.push((index, crc, list));
            list
        };
    if let Ok(mut slot) = PACKED.write() {
        *slot = Some(list);
        PACKED_ACTIVE.store(true, std::sync::atomic::Ordering::Release);
    }
    Ok(CATALOGUE[index].name)
}

/// The catalogue's packs again, a game's own pack forgotten.
pub fn clear_packed_pack() {
    PACKED_ACTIVE.store(false, std::sync::atomic::Ordering::Release);
    if let Ok(mut slot) = PACKED.write() {
        *slot = None;
    }
}

/// The patches of the catalogue, without a game's own pack.
fn base_patches() -> &'static [BuiltinPatch] {
    static PATCHES: std::sync::OnceLock<Vec<BuiltinPatch>> = std::sync::OnceLock::new();
    PATCHES.get_or_init(|| {
        CATALOGUE
            .iter()
            .filter_map(|patch| {
                if patch.pack_file.is_empty() {
                    return Some(*patch);
                }
                let bps = crate::pack_files::get(patch.pack_file)?;
                Some(BuiltinPatch { bps, ..*patch })
            })
            .collect()
    })
}

/// Every patch the catalogue knows, its pack there or not (the file names a release must ship).
#[must_use]
pub fn catalogue() -> &'static [BuiltinPatch] {
    &CATALOGUE
}

/// The image with the built-in patch made for it, or `None` when no patch matches (or the one
/// that matches does not apply cleanly, which its checksums would tell).
#[must_use]
pub fn apply(image: &[u8]) -> Option<PatchedRom> {
    apply_with(image, None)
}

/// The same, and when no patch is made for `image`, `forced` applied all the same (Rust-only,
/// owner request: a ROM hack of the game, or another version of it, may well run with it): its
/// checksums are not asked for, only the size of the data it was made for.
#[must_use]
pub fn apply_with(image: &[u8], forced: Option<&'static BuiltinPatch>) -> Option<PatchedRom> {
    let (start, end) = data_bounds(image);
    let data = &image[start..end];
    let crc = crc32(data);
    let (patch, checked) = match patches().iter().find(|patch| patch.source_crc == crc) {
        Some(patch) => (patch, true),
        None => match pack_matching(image, data) {
            Some((patch, _)) => (patch, true),
            None => (forced?, false),
        },
    };
    if crate::hack_pack::is_pack(patch.bps) {
        // A hack pack: the widescreen's hooks checked and applied (the groups of it that find
        // their bytes); the ROM keeps its size, the code goes to the extension's memory.
        let pack = crate::hack_pack::HackPack::read(patch.bps)?;
        let applied = pack.resolve(data, &crate::hack_pack::RomTraits::of(image, data));
        let widescreen = applied.component(crate::hack_pack::WIDESCREEN)?;
        let mut patched_image = image[..end].to_vec();
        widescreen.apply(&mut patched_image[start..], true);
        return Some(PatchedRom {
            image: patched_image,
            name: patch.name,
            code: applied.code,
        });
    }
    let patched = apply_bps_checked(patch.bps, data, checked).ok()?;
    // What comes before the data (the header, a trainer) stays; bytes past the size the header
    // gives do not.
    let mut patched_image = Vec::with_capacity(start + patched.len());
    patched_image.extend_from_slice(&image[..start]);
    if patched.len() != data.len() {
        resize_prg(&mut patched_image, data.len(), patched.len());
    }
    patched_image.extend_from_slice(&patched);
    Some(PatchedRom {
        image: patched_image,
        name: patch.name,
        code: &[],
    })
}

/// The built-in hack pack that applies best to `image` (its data `data`, PRG-ROM then CHR-ROM),
/// whatever its CRC: another build of the game, or a ROM hack, whose hooked code (and the code
/// the hack relies on) is the same, of the region and on a mapper the pack is made for (see
/// [`crate::hack_pack`]). Best: its widescreen applies, then the most groups, then the first in
/// [`patches`] (two builds of a game may share an aid's bytes but not the widescreen's).
fn pack_matching(
    image: &[u8],
    data: &[u8],
) -> Option<(&'static BuiltinPatch, crate::hack_pack::AppliedPack)> {
    let traits = crate::hack_pack::RomTraits::of(image, data);
    let score = |applied: &crate::hack_pack::AppliedPack| {
        let widescreen = applied.component(crate::hack_pack::WIDESCREEN).is_some();
        let groups: usize = applied
            .components
            .iter()
            .map(|component| component.groups.len())
            .sum();
        (widescreen, groups)
    };
    let mut best: Option<(&'static BuiltinPatch, crate::hack_pack::AppliedPack)> = None;
    for patch in patches() {
        let Some(pack) = crate::hack_pack::HackPack::read(patch.bps) else {
            continue;
        };
        let applied = pack.resolve(data, &traits);
        if applied.applies()
            && best
                .as_ref()
                .is_none_or(|(_, kept)| score(&applied) > score(kept))
        {
            best = Some((patch, applied));
        }
    }
    best
}

/// The hack pack of the built-in patch made for `image`, as it applies to it (its components
/// that find their bytes, each judged apart): what the core takes the pack's aids from (their
/// options), with or without the advanced mode.
#[must_use]
pub fn pack_for(image: &[u8]) -> Option<(&'static BuiltinPatch, crate::hack_pack::AppliedPack)> {
    let data = rom_data(image);
    // The pack of the ROM's CRC first; when its gate refuses it (a header that says another
    // region), the pack its signatures take, another build's of the same code among them.
    for_data_crc(crc32(data))
        .and_then(|patch| {
            let applied = crate::hack_pack::HackPack::read(patch.bps)?
                .resolve(data, &crate::hack_pack::RomTraits::of(image, data));
            applied.applies().then_some((patch, applied))
        })
        .or_else(|| pack_matching(image, data))
}

/// A patch that adds PRG-ROM (16 KiB banks after the game's, for the widescreen extension's PRG
/// window; the CHR-ROM stays as it is, after them): the header in `header` (the bytes before the
/// data) gets the new PRG size, data of `before` bytes becoming `after`.
fn resize_prg(header: &mut [u8], before: usize, after: usize) {
    const BANK: usize = 16 * 1024;
    if header.len() < HEADER_SIZE || !header.starts_with(b"NES") {
        return;
    }
    let Some(added) = after.checked_sub(before).filter(|added| added % BANK == 0) else {
        return;
    };
    let nes2 = header[7] & 0x0C == 0x08;
    let high = if nes2 { header[9] & 0x0F } else { 0 };
    let banks = u16::from_le_bytes([header[4], high]) + u16::try_from(added / BANK).unwrap_or(0);
    let [low, high] = banks.to_le_bytes();
    header[4] = low;
    if nes2 {
        header[9] = (header[9] & 0xF0) | (high & 0x0F);
    }
}

/// The built-in patch made for `image` (iNES header or not), if any.
#[must_use]
pub fn patch_for(image: &[u8]) -> Option<&'static BuiltinPatch> {
    for_data_crc(data_crc(image))
        .or_else(|| pack_matching(image, rom_data(image)).map(|(patch, _)| patch))
}

/// The margin the hack called `name` asks for once, at reset (its `wide_boot`), and again only
/// through its aids: the host asks for it after restoring a state made before that ask (a state
/// of the game without the hack), which would otherwise keep the sprites out of the margins until
/// the next reset. `None` for the hacks that ask every frame.
#[must_use]
pub fn margin_at_reset(name: &str) -> Option<u8> {
    // The Goonies II asks for 88 (its `MAX_MARGIN`: the objects' band on the other page).
    const ASKED_88_AT_RESET: &[&str] = &[GOONIES2_USA, GOONIES2_EUROPE, GOONIES2_JAPAN];
    const ASKED_AT_RESET: &[&str] = &[
        TMNT2_USA,
        TMNT2_EUROPE,
        TMNT2_AUSTRALIA,
        TMNT2_JAPAN,
        KI_USA,
        KI_REV1,
        KI_REV1_VC,
        LF_USA,
        LF_REV1,
        LF_EUROPE_VC,
        LF_EUROPE,
        SAL_JAPAN,
        TMNT3_USA,
        TMNT3_JAPAN,
        BLADESOFSTEEL_USA,
        BLADESOFSTEEL_USA_VC,
        BLADESOFSTEEL_EUROPE,
        BLADESOFSTEEL_EUROPE_VC,
        SUPERDODGEBALL_USA,
        SUPERDODGEBALL_USA_VC,
        SUPERDODGEBALL_JAPAN,
        SUPERDODGEBALL_JAPAN_VC,
        ADVENTUREISLAND2_USA,
        GREMLINS2_USA,
        GREMLINS2_EUROPE,
        GREMLINS2_EUROPE_BETA,
        GREMLINS2_JAPAN,
        GREMLINS2_USA_BETA,
        DRAGONWARRIOR4_USA,
        DRAGONQUEST4_JAPAN,
        DRAGONQUEST4_JAPAN_REV1,
        DESTINYEMPEROR_USA,
        TENCHIOKURAU_JAPAN,
        TENCHIOKURAU_JAPAN_REV1,
        METALGEAR_USA,
        METALGEAR_EUROPE,
        METALGEAR_JAPAN,
        DRAGONWARRIOR2_USA,
        DRAGONQUEST2_JAPAN,
        LITTLENEMO_USA,
        LITTLENEMO_EUROPE,
        LITTLENEMO_JAPAN,
        GIJOE_USA,
        BUCKYOHARE_USA,
        BUCKYOHARE_EUROPE,
        BUCKYOHARE_JAPAN,
        TMNT_USA,
        TMNT_EUROPE,
        TMNT_EUROPE_VC,
        TMNT_ITALY,
        TMNT_JAPAN,
        TMNT_JAPAN_VC,
        DARKWINGDUCK_USA,
        DARKWINGDUCK_EUROPE,
        DARKWINGDUCK_AFTERNOON,
        DARKWINGDUCK_GERMANY,
        LITTLESAMSON_USA,
        LITTLESAMSON_EUROPE,
        LITTLESAMSON_JAPAN,
        GARGOYLESQUEST2_USA,
        GARGOYLESQUEST2_EUROPE,
        REDARREMER2_JAPAN,
        CLASHATDEMONHEAD_USA,
        CLASHATDEMONHEAD_JAPAN,
        CLASHATDEMONHEAD_JAPAN_BETA,
    ];
    if ASKED_88_AT_RESET.contains(&name) {
        return Some(88);
    }
    // Every one of them asks for all the margin the host offers (`MAX_MARGIN` in its wide.s).
    ASKED_AT_RESET.contains(&name).then_some(248)
}

/// The built-in patch called `name`, if any.
#[must_use]
pub fn by_name(name: &str) -> Option<&'static BuiltinPatch> {
    patches().iter().find(|patch| patch.name == name)
}

/// CRC-32 of the data of `image`: its PRG-ROM and CHR-ROM, without the iNES header, a trainer
/// or bytes past the sizes the header gives (an overdump). It is the CRC the No-Intro set gives.
#[must_use]
pub fn data_crc(image: &[u8]) -> u32 {
    crc32(rom_data(image))
}

/// MD5 of the same data as [`data_crc`]. Behind an iNES header, it is the hash RetroAchievements
/// knows a NES game by (rcheevos leaves the 16-byte header out), on a dump without a trainer or
/// an overdump.
#[must_use]
pub fn data_md5(image: &[u8]) -> [u8; 16] {
    crate::movie::fm2::md5(rom_data(image))
}

/// The data of `image`, as [`data_crc`] reads it.
#[must_use]
pub fn rom_data(image: &[u8]) -> &[u8] {
    let (start, end) = data_bounds(image);
    &image[start..end]
}

/// Where the data of `image` starts and ends: after the header and a trainer, up to the sizes
/// the header gives (iNES, or NES 2.0 with its high bits); a whole headerless image.
#[must_use]
pub fn data_bounds(image: &[u8]) -> (usize, usize) {
    if !image.starts_with(b"NES\x1A") || image.len() <= HEADER_SIZE {
        return (0, image.len());
    }
    let trainer = if image[6] & 0x04 == 0 { 0 } else { 512 };
    let start = (HEADER_SIZE + trainer).min(image.len());
    let nes2 = image[7] & 0x0C == 0x08;
    let units = |low: u8, high: u8| {
        if nes2 && high == 0x0F {
            // The exponent form, never used by a game a patch is made for: the whole rest.
            None
        } else {
            Some(usize::from(low) | (usize::from(if nes2 { high } else { 0 }) << 8))
        }
    };
    let size = units(image[4], image[9] & 0x0F)
        .zip(units(image[5], image[9] >> 4))
        .map(|(prg, chr)| prg * 16 * 1024 + chr * 8 * 1024)
        .filter(|size| *size > 0);
    let end = size.map_or(image.len(), |size| (start + size).min(image.len()));
    (start, end)
}

/// The size of the data `patch` was made for, from its BPS header.
#[must_use]
pub fn source_size(patch: &BuiltinPatch) -> Option<usize> {
    let mut reader = Reader {
        bytes: patch.bps,
        position: 4,
    };
    reader.number().ok()
}

/// The built-in patch made for ROM data (iNES header excluded) of CRC-32 `crc`, if any.
#[must_use]
pub fn for_data_crc(crc: u32) -> Option<&'static BuiltinPatch> {
    patches().iter().find(|patch| patch.source_crc == crc)
}

/// The built-in patch made for the game named `name` (a ROM file or a profile title), whichever
/// version of it the ROM is: the patch whose game's words the name starts with ("Zelda II - The
/// Adventure of Link (Europe)" is Zelda II's, "Mega Man 3" is no one's).
#[must_use]
pub fn for_game_name(name: &str) -> Option<&'static BuiltinPatch> {
    let mut wanted = words(name);
    // A title whose article comes after it, as No-Intro writes them ("Legend of Zelda, The").
    if let Some(at) = name.find(", The").filter(|&at| !name[..at].contains('(')) {
        let title = words(&name[..at]).len();
        if wanted.get(title).is_some_and(|word| word == "the") {
            let article = wanted.remove(title);
            wanted.insert(0, article);
        }
    }
    // The longest game that names it, and not one whose number goes on ("Super Mario Bros. 3"
    // is not "Super Mario Bros.", "Castlevania II" not "Castlevania"); of a game's several
    // builds, the first listed (`max_by_key` keeps the last of equals: the list reversed).
    patches()
        .iter()
        .rev()
        .filter(|patch| {
            let game = words(patch.game);
            !game.is_empty()
                && wanted.starts_with(&game)
                && !wanted.get(game.len()).is_some_and(|next| is_number(next))
        })
        .max_by_key(|patch| patch.game.len())
}

/// The words of `text`: its runs of letters and digits, lower case.
fn words(text: &str) -> Vec<String> {
    text.split(|character: char| !character.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

/// Whether `word` is a number, in figures or in Roman numerals (the sequel of a game).
fn is_number(word: &str) -> bool {
    word.chars().all(|character| character.is_ascii_digit())
        || (word.len() <= 4
            && word
                .chars()
                .all(|character| matches!(character, 'i' | 'v' | 'x')))
}

/// Whether the game whose data (iNES header excluded) has CRC-32 `crc` can be widened: a
/// built-in patch is made for it, or a margin decoder reads it as it is.
#[must_use]
pub fn widescreen_capable(crc: u32) -> bool {
    for_data_crc(crc).is_some() || crate::wide_decode::for_rom(crc).is_some()
}

/// Whether a built-in patch is made for `image` (iNES header or not).
#[must_use]
pub fn matches(image: &[u8]) -> bool {
    patch_for(image).is_some()
}

/// Why a BPS patch did not apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BpsError {
    /// Not a BPS patch, or one cut short.
    Malformed,
    /// The source is not the one the patch was made for.
    WrongSource,
    /// The result does not have the checksum the patch promises.
    WrongTarget,
}

/// Applies the BPS patch `patch` to `source` and returns the target.
///
/// # Errors
/// [`BpsError`] when the patch is malformed, made for another source, or produces a target
/// whose checksum differs from the one it carries.
pub fn apply_bps(patch: &[u8], source: &[u8]) -> Result<Vec<u8>, BpsError> {
    apply_bps_checked(patch, source, true)
}

/// [`apply_bps`], the checksums of the source and of the target asked for only when `checked`
/// (a forced patch: only the size of the source must be the one the patch was made for).
fn apply_bps_checked(patch: &[u8], source: &[u8], checked: bool) -> Result<Vec<u8>, BpsError> {
    if patch.len() < 4 + 12 || !patch.starts_with(b"BPS1") {
        return Err(BpsError::Malformed);
    }

    let footer_at = patch.len() - 12;
    let footer = |index: usize| {
        let bytes = patch.get(footer_at + (4 * index)..footer_at + (4 * index) + 4);
        bytes
            .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
            .map(u32::from_le_bytes)
            .ok_or(BpsError::Malformed)
    };
    if crc32(&patch[..footer_at + 8]) != footer(2)? {
        return Err(BpsError::Malformed);
    }
    if checked && crc32(source) != footer(0)? {
        return Err(BpsError::WrongSource);
    }

    let mut reader = Reader {
        bytes: &patch[..footer_at],
        position: 4,
    };
    let source_size = reader.number()?;
    let target_size = reader.number()?;
    let metadata_size = reader.number()?;
    if source_size != source.len() {
        return Err(BpsError::WrongSource);
    }
    reader.skip(metadata_size)?;

    let mut target = Vec::with_capacity(target_size);
    let mut source_offset: usize = 0;
    let mut target_offset: usize = 0;
    while reader.position < reader.bytes.len() {
        let action = reader.number()?;
        let length = (action >> 2) + 1;
        match action & 3 {
            0 => {
                let start = target.len();
                let bytes = source
                    .get(start..start + length)
                    .ok_or(BpsError::Malformed)?;
                target.extend_from_slice(bytes);
            }
            1 => {
                let bytes = reader.take(length)?;
                target.extend_from_slice(bytes);
            }
            2 => {
                source_offset = offset(source_offset, reader.number()?)?;
                let bytes = source
                    .get(source_offset..source_offset + length)
                    .ok_or(BpsError::Malformed)?;
                target.extend_from_slice(bytes);
                source_offset += length;
            }
            _ => {
                target_offset = offset(target_offset, reader.number()?)?;
                for _ in 0..length {
                    // Byte by byte: the copy may overlap the bytes it is writing.
                    let byte = *target.get(target_offset).ok_or(BpsError::Malformed)?;
                    target.push(byte);
                    target_offset += 1;
                }
            }
        }
        if target.len() > target_size {
            return Err(BpsError::Malformed);
        }
    }

    if target.len() != target_size || (checked && crc32(&target) != footer(1)?) {
        return Err(BpsError::WrongTarget);
    }
    Ok(target)
}

/// A relative BPS offset: bit 0 is the sign, the rest the distance.
fn offset(base: usize, encoded: usize) -> Result<usize, BpsError> {
    let distance = encoded >> 1;
    if encoded & 1 == 0 {
        base.checked_add(distance)
    } else {
        base.checked_sub(distance)
    }
    .ok_or(BpsError::Malformed)
}

struct Reader<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, BpsError> {
        let byte = *self.bytes.get(self.position).ok_or(BpsError::Malformed)?;
        self.position += 1;
        Ok(byte)
    }

    fn take(&mut self, length: usize) -> Result<&'a [u8], BpsError> {
        let bytes = self
            .bytes
            .get(self.position..self.position + length)
            .ok_or(BpsError::Malformed)?;
        self.position += length;
        Ok(bytes)
    }

    fn skip(&mut self, length: usize) -> Result<(), BpsError> {
        self.take(length).map(|_| ())
    }

    /// A BPS number: seven bits per byte, the last byte flagged, each continuation adding one.
    fn number(&mut self) -> Result<usize, BpsError> {
        let mut value: usize = 0;
        let mut shift: usize = 1;
        loop {
            let byte = self.byte()?;
            value = usize::from(byte & 0x7F)
                .checked_mul(shift)
                .and_then(|part| value.checked_add(part))
                .ok_or(BpsError::Malformed)?;
            if byte & 0x80 != 0 {
                return Ok(value);
            }
            shift = shift.checked_mul(128).ok_or(BpsError::Malformed)?;
            value = value.checked_add(shift).ok_or(BpsError::Malformed)?;
        }
    }
}

/// CRC-32 (IEEE, the one of zlib and of the ROM databases).
#[must_use]
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 0 {
                crc >> 1
            } else {
                (crc >> 1) ^ 0xEDB8_8320
            };
        }
    }
    !crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_game_s_own_pack_stands_in_its_entry_s_place() {
        // The same bytes as the folder's pack, so that the tests running beside see no change.
        let file = "smb1-world-widescreen.zxpk";
        let Some(bytes) = crate::pack_files::get(file) else {
            return;
        };
        let name = set_packed_pack(file, bytes, &[]).expect("the pack's entry");
        let entry = patches()
            .iter()
            .find(|patch| patch.name == name)
            .expect("entry");
        assert_ne!(entry.bps.as_ptr(), bytes.as_ptr());
        assert_eq!(entry.bps, bytes);
        assert_eq!(patches().len(), base_patches().len());
        // Set again: the same list, nothing more kept.
        set_packed_pack(file, bytes, &[]).expect("again");
        let again = patches()
            .iter()
            .find(|patch| patch.name == name)
            .expect("entry");
        assert_eq!(again.bps.as_ptr(), entry.bps.as_ptr());
        clear_packed_pack();
        let back = patches()
            .iter()
            .find(|patch| patch.name == name)
            .expect("entry");
        assert_eq!(back.bps.as_ptr(), bytes.as_ptr());
        assert!(set_packed_pack("x.zxpk", b"BPS1", &[]).is_err());
        assert!(!PACKED_ACTIVE.load(std::sync::atomic::Ordering::Acquire));
    }

    /// A BPS number as the format writes it.
    fn number(mut value: usize) -> Vec<u8> {
        let mut out = Vec::new();
        loop {
            #[allow(clippy::cast_possible_truncation)] // Masked to seven bits.
            let low = (value & 0x7F) as u8;
            value >>= 7;
            if value == 0 {
                out.push(0x80 | low);
                return out;
            }
            out.push(low);
            value -= 1;
        }
    }

    fn patch(source: &[u8], target: &[u8], actions: &[u8]) -> Vec<u8> {
        let mut patch = b"BPS1".to_vec();
        patch.extend(number(source.len()));
        patch.extend(number(target.len()));
        patch.extend(number(0));
        patch.extend_from_slice(actions);
        patch.extend(crc32(source).to_le_bytes());
        patch.extend(crc32(target).to_le_bytes());
        let crc = crc32(&patch);
        patch.extend(crc.to_le_bytes());
        patch
    }

    #[test]
    fn the_hacks_that_ask_at_reset_only_get_their_margin_after_a_restore() {
        for name in [TMNT2_USA, TMNT3_USA, KI_USA, LF_USA, BLADESOFSTEEL_USA] {
            assert!(by_name(name).is_some(), "{name} is in the catalogue");
            assert_eq!(margin_at_reset(name), Some(248), "{name}");
        }
        for name in [SUPERDODGEBALL_USA, ADVENTUREISLAND2_USA, KI_REV1, KI_REV1_VC] {
            assert_eq!(margin_at_reset(name), Some(248), "{name}");
        }
        for name in [GOONIES2_USA, GOONIES2_EUROPE, GOONIES2_JAPAN] {
            assert!(by_name(name).is_some(), "{name} is in the catalogue");
            assert_eq!(margin_at_reset(name), Some(88), "{name}");
        }
        for name in [DARKWINGDUCK_USA, DARKWINGDUCK_EUROPE, DARKWINGDUCK_AFTERNOON, DARKWINGDUCK_GERMANY] {
            assert!(by_name(name).is_some(), "{name} is in the catalogue");
            assert_eq!(margin_at_reset(name), Some(248), "{name}");
        }
        // Ice Hockey asks every frame, from its NMI.
        assert_eq!(margin_at_reset(ICEHOCKEY_USA), None);
    }

    #[test]
    fn a_game_is_found_by_the_start_of_its_name() {
        let zelda = for_game_name("Zelda II - The Adventure of Link (Europe)").unwrap();
        assert_eq!(ZELDA2_USA, zelda.name);
        assert_eq!(
            Some(MEGAMAN2_USA),
            for_game_name("Mega Man 2 (U)").map(|patch| patch.name)
        );
        assert_eq!(
            Some(MEGAMAN3_USA),
            for_game_name("Mega Man 3 (USA)").map(|patch| patch.name)
        );
        assert_eq!(
            Some(MEGAMAN1_USA),
            for_game_name("Mega Man (Europe)").map(|patch| patch.name)
        );
        assert_eq!(
            for_game_name("Mega Man 4 (Europe)").map(|patch| patch.game),
            Some("Mega Man 4")
        );
        assert!(for_game_name("Mega Man X (USA)").is_none());
        assert_eq!(
            for_game_name("Super Mario Bros. 3 (Europe)").map(|patch| patch.name),
            Some(SMB3_USA)
        );
        assert_eq!(
            for_game_name("Super Mario Bros. (Europe)").map(|patch| patch.name),
            Some(SMB1_WORLD)
        );
        assert_eq!(
            for_game_name("Super Mario Bros. 2 (USA)").map(|patch| patch.name),
            Some(SMB2_USA)
        );
        assert_eq!(
            for_game_name("Castlevania (Europe)").map(|patch| patch.game),
            Some("Castlevania")
        );
        assert_eq!(
            for_game_name("Castlevania II - Simon's Quest (USA)").map(|patch| patch.name),
            Some(CASTLEVANIA2_USA)
        );
        assert_eq!(
            for_game_name("Castlevania III - Dracula's Curse (USA)").map(|patch| patch.name),
            Some(CASTLEVANIA3_USA)
        );
        assert_eq!(
            Some(ADVENTURE_ISLAND_USA),
            for_game_name("Adventure Island (Europe)").map(|patch| patch.name)
        );
        assert_eq!(
            Some(ADVENTUREISLAND2_USA),
            for_game_name("Adventure Island II (USA)").map(|patch| patch.name)
        );
        assert!(for_game_name("Adventure Island 3 (USA)").is_none());
        assert!(for_game_name("Adventure Islands").is_none());
        assert_eq!(
            Some(FINAL_FANTASY_USA),
            for_game_name("Final Fantasy (Japan)").map(|patch| patch.name)
        );
        assert!(for_game_name("Final Fantasy II (Japan)").is_none());
        assert!(for_game_name("Final Fantasy III (Japan)").is_none());
        assert_eq!(
            for_game_name("Legend of Zelda, The (USA)").map(|patch| patch.name),
            Some(ZELDA1_USA)
        );
        assert!(for_game_name("").is_none());
    }

    #[test]
    fn crc32_matches_the_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn numbers_round_trip() {
        for value in [0, 1, 127, 128, 129, 16_511, 16_512, 1 << 20] {
            let bytes = number(value);
            let mut reader = Reader {
                bytes: &bytes,
                position: 0,
            };
            assert_eq!(reader.number(), Ok(value));
        }
    }

    #[test]
    fn source_read_target_read_and_copies() {
        let source = b"ABCDEFGH";
        let target = b"ABxyEFGHGH";
        let mut actions = Vec::new();
        actions.extend(number(1 << 2)); // SourceRead 2: "AB"
        actions.extend(number((1 << 2) | 1)); // TargetRead 2: "xy"
        actions.extend(b"xy");
        actions.extend(number((3 << 2) | 2)); // SourceCopy 4 from +4: "EFGH"
        actions.extend(number(4 << 1));
        actions.extend(number((1 << 2) | 3)); // TargetCopy 2 from +6: "GH"
        actions.extend(number(6 << 1));
        let patch = patch(source, target, &actions);
        assert_eq!(apply_bps(&patch, source), Ok(target.to_vec()));
        assert_eq!(apply_bps(&patch, b"ABCDEFGX"), Err(BpsError::WrongSource));
    }

    #[test]
    fn a_patch_adding_prg_banks_grows_the_header() {
        let mut header = b"NES".to_vec();
        header.extend_from_slice(&[2, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        resize_prg(&mut header, 40 * 1024, 72 * 1024);
        assert_eq!(header[4], 4, "two banks added");
        assert_eq!(header[5], 1, "the CHR-ROM stays");
        resize_prg(&mut header, 40 * 1024, 41 * 1024);
        assert_eq!(header[4], 4, "not whole banks: left alone");
    }

    #[test]
    fn unknown_roms_are_left_alone() {
        let mut image = b"NES\x1A".to_vec();
        image.resize(16 + 1024, 0);
        assert_eq!(apply(&image), None);
    }

    /// The Zelda II (USA) ROM from `ZAXNES_ROMS`, or `None` when the folder is not set or does not
    /// hold it: the tests that need it are `#[ignore]`d, and skip.
    fn zelda2_usa_rom() -> Option<Vec<u8>> {
        let folder = std::env::var_os("ZAXNES_ROMS")?;
        let path = std::path::Path::new(&folder).join("Zelda II - The Adventure of Link (USA).nes");
        std::fs::read(path).ok()
    }

    /// Needs `ZAXNES_ROMS` with `Zelda II - The Adventure of Link (USA).nes`.
    #[test]
    #[ignore = "needs a commercial ROM (ZAXNES_ROMS)"]
    fn the_zelda_ii_patch_applies_to_the_usa_rom() {
        let Some(image) = zelda2_usa_rom() else {
            return;
        };
        // The patch is found by the CRC-32 of the ROM's data, the build it is made for.
        assert_eq!(
            for_data_crc(data_crc(&image)).map(|patch| patch.name),
            Some(ZELDA2_USA)
        );
        let patched = apply(&image).map(|rom| rom.image).unwrap_or_default();
        assert_eq!(patched.len(), image.len());
        assert_eq!(patched[..16], image[..16], "the player's header is kept");

        // An overdump and a trainer leave the data, and so the patch, as they are.
        let mut overdump = image.clone();
        overdump.extend_from_slice(&[0xFF; 1024]);
        assert_eq!(data_crc(&image), data_crc(&overdump));
        assert_eq!(
            Some(ZELDA2_USA),
            patch_for(&overdump).map(|patch| patch.name)
        );
        let mut trainer = image[..16].to_vec();
        trainer[6] |= 0x04;
        trainer.extend_from_slice(&[0x55; 512]);
        trainer.extend_from_slice(&image[16..]);
        assert_eq!(data_crc(&image), data_crc(&trainer));
        assert!(apply(&trainer).is_some());

        // A ROM hack that changes the code the hack hooks does not take the patch. The byte
        // flipped is the first of the widescreen's first hook, read from the pack as it resolves
        // against this ROM rather than written here, so it follows the hack when `z2pack` moves
        // it; `HackPack::resolve` lists a component's hooks group by group, so it belongs to the
        // "core" group, the one every other group requires (a component applies only when its
        // first group does). A change the pack does not look at is another matter and another
        // test: `a_change_to_the_chr_rom_alone_still_takes_the_zelda_ii_patch`.
        let zelda = by_name(ZELDA2_USA).expect("the patch");
        let (_, dump) = pack_for(&image).expect("the pack of the dump");
        let hooked = dump
            .component(crate::hack_pack::WIDESCREEN)
            .expect("its widescreen")
            .hooks[0]
            .0;
        let (start, _) = data_bounds(&image);
        let mut hack = image.clone();
        hack[start + hooked] ^= 0x01;
        assert!(apply(&hack).is_none());
        // Its aid hooks other bytes and is untouched: the pack's components are judged apart, so
        // the refusal above is the widescreen's own and not the pack going unrecognised.
        let (patch, applied) = pack_for(&hack).expect("the pack by signatures");
        assert_eq!(patch.name, ZELDA2_USA);
        assert!(applied.component(crate::hack_pack::WIDESCREEN).is_none());
        assert!(zelda.is_aid("invincible"));
        assert!(applied.component("invincible").is_some());
        // "No slowdown" is the widescreen's in every pack, even where it is a component of its
        // own (Bionic Commando, owner's report 2026-12-29): never among the aids.
        for patch in patches() {
            assert!(!patch.is_aid("no_slowdown"), "{}", patch.name);
        }
        // Forcing does not help, and must not: it only leaves the checksums of a BPS patch
        // unasked (`apply_bps_checked`), and every built-in patch is a hack pack, whose hooks are
        // checked byte by byte whatever the CRC. `zax-app` gates its own force button on the same
        // rule (`ui::handheld::hacks`: a hack pack is never forced, its signatures decide), and
        // `source_size`, which reads the size out of a BPS header, has none to read in a pack.
        assert!(apply_with(&hack, Some(zelda)).is_none());
        assert_eq!(source_size(zelda), None);
    }

    /// A change to the CHR-ROM alone leaves the patch in place: the Zelda II pack hooks 46 places
    /// and checks 12, every one of them in the PRG-ROM, so a recolour, a translation of the
    /// graphics or another dump's CHR still takes the hack — by the pack's signatures, the CRC-32
    /// the patch records having moved with the byte.
    ///
    /// Deliberate, and not a checksum left too loose. `15927846` ("Hack packs, format 2"), the
    /// commit that made this patch a pack, opens with "a pack can now follow other dumps,
    /// translations and ROM hacks of its game"; `docs/HACK-PACKS.md` reports this very experiment
    /// ("checked on a Mega Man 6 ROM with one byte changed outside the hooks: the pack applies"),
    /// without forcing; and `spec/changes/Q-108.md` §2 names the signature search one of the three
    /// ways a patch is chosen, marks it *vérifié* — forcing being the only unverified one — and
    /// makes "origine et compatibles" the default level. It is load-bearing: of the 98 original
    /// dumps of `test-originals`, `zax-harness packs` finds 52 by their signatures and 45 by their
    /// CRC, the Virtual Console, Switch Online and other re-release dumps among the 52.
    ///
    /// Needs `ZAXNES_ROMS` with `Zelda II - The Adventure of Link (USA).nes`.
    #[test]
    #[ignore = "needs a commercial ROM (ZAXNES_ROMS)"]
    fn a_change_to_the_chr_rom_alone_still_takes_the_zelda_ii_patch() {
        let Some(image) = zelda2_usa_rom() else {
            return;
        };
        let (start, end) = data_bounds(&image);
        assert_eq!(end, image.len(), "the dump is no overdump");
        // Where the CHR-ROM starts, as `data_bounds` reads a size (iNES, or NES 2.0 with its high
        // bits): the last byte of the data is past it, so it is a CHR byte and not a PRG one.
        let nes2 = image[7] & 0x0C == 0x08;
        let prg_units =
            usize::from(image[4]) | (usize::from(if nes2 { image[9] & 0x0F } else { 0 }) << 8);
        let chr_at = start + prg_units * 16 * 1024;
        let last = image.len() - 1;
        assert!(chr_at < end && last >= chr_at);

        let (_, dump) = pack_for(&image).expect("the pack of the dump");
        let mut recoloured = image.clone();
        recoloured[last] ^= 0x01;

        // The CRC the patch records covers the whole data, the CHR-ROM included, so the fast path
        // no longer finds it...
        assert_ne!(data_crc(&recoloured), data_crc(&image));
        assert!(for_data_crc(data_crc(&recoloured)).is_none());
        // ... and the signatures do, with the same components and the same groups as the dump.
        let (patch, applied) = pack_for(&recoloured).expect("the pack by signatures");
        assert_eq!(patch.name, ZELDA2_USA);
        assert_eq!(applied.components, dump.components);
        let patched = apply(&recoloured).expect("the patch applies by signatures");
        assert_eq!(patched.name, ZELDA2_USA);
        assert_eq!(patched.image.len(), recoloured.len());

        // The same for a CHR-ROM short of 8 KiB: the PRG-ROM, and so every hook and every check,
        // is where the pack looks for it. (A PRG-ROM of another size is another matter — the pack
        // places its hooks by 16 KiB bank, the last counted from the end, which `hack_pack`'s own
        // tests cover.)
        let short = &image[..image.len() - 8 * 1024];
        assert!(for_data_crc(data_crc(short)).is_none());
        assert_eq!(
            pack_for(short).map(|(patch, _)| patch.name),
            Some(ZELDA2_USA)
        );
        assert_eq!(apply(short).map(|rom| rom.image.len()), Some(short.len()));
    }

    #[test]
    fn every_pack_file_is_there_when_packs_are() {
        // With packs at hand (built in or in the folder), the whole set: a missing file is a
        // release without one of its games' widescreen.
        let report = crate::pack_files::report();
        if report.embedded + report.from_folder == 0 {
            return;
        }
        for patch in catalogue() {
            assert!(
                patch.pack_file.is_empty() || crate::pack_files::get(patch.pack_file).is_some(),
                "{}: {} missing",
                patch.name,
                patch.pack_file
            );
        }
    }

    #[test]
    fn a_hack_of_the_host_patches_nothing() {
        for patch in &HOST_HACKS {
            assert!(patch.bps.is_empty() && patch.pack_file.is_empty(), "{}", patch.name);
            // Its options are the host's: none reaches the ROM's $500A.
            assert!(patch.options.iter().all(|option| option.bit >= 8), "{}", patch.name);
            assert!(
                patches().iter().all(|other| other.source_crc != patch.source_crc),
                "{}: a patch of the catalogue is made for its ROM too",
                patch.name
            );
            assert!(crate::wide_decode::camera_for_rom(patch.source_crc).is_some());
        }
        assert!(host_hack_for(0x6A92_7AE7).is_none());
    }

    #[test]
    fn the_built_in_patches_are_well_formed() {
        for patch in patches() {
            // A hack pack: it reads, and its widescreen is one of its components, unless it is
            // a pack of aids alone (Nova the Squirrel; Faxanadu, whose level select's code runs
            // in the execution zone).
            if crate::hack_pack::is_pack(patch.bps) {
                let pack = crate::hack_pack::HackPack::read(patch.bps);
                assert!(
                    pack.is_some_and(|pack| {
                        pack.component(crate::hack_pack::WIDESCREEN).is_some()
                            || (!pack.components.is_empty()
                                && (pack.code.is_empty() || patch.boot_zone))
                    }),
                    "{}",
                    patch.name
                );
                continue;
            }
            assert!(patch.bps.starts_with(b"BPS1"), "{}", patch.name);
            let footer = patch.bps.len() - 12;
            let source_crc = u32::from_le_bytes([
                patch.bps[footer],
                patch.bps[footer + 1],
                patch.bps[footer + 2],
                patch.bps[footer + 3],
            ]);
            assert_eq!(source_crc, patch.source_crc, "{}", patch.name);
        }
    }
}
