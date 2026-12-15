//! Lot EVERDRIVE: the official `edio` sample (krikzz `edn8-pro-pub`, MIT, `tests/data/everdrive`)
//! run by the CPU against the emulated cart.

use zax_nes::everdrive::sd::MemoryCard;
use zax_nes::everdrive::{ArmReason, EverDriveMode};
use zax_nes::NesCore;

const EDIO: &[u8] = include_bytes!("data/everdrive/edio.nes");

fn run(mode: EverDriveMode, card: MemoryCard, frames: u32) -> NesCore {
    let mut core = NesCore::new();
    let loaded = core.load_rom(EDIO, "edio.nes");
    assert!(loaded.success, "{:?}", loaded.error);
    core.set_everdrive(mode, Box::new(card), "/edio.nes", 1_767_225_600);
    for _ in 0..frames {
        core.run_frame(0);
    }
    core
}

#[test]
fn the_sample_writes_its_file_and_reads_the_cart() {
    let mut card = MemoryCard::new(1 << 20);
    card.insert("EDN8/nesos.nes", b"NES\x1A-the-os-image-");
    let core = run(EverDriveMode::Auto, card, 120);
    let cart = core.everdrive().expect("inserted");
    assert!(cart.armed().is_some(), "{:?}", cart.trace());
    let trace = cart.trace().join("\n");
    for step in [
        "open /EDN8/sysdata/registry.bin",
        "mem read 0x800210 +0xA",
        "open /edn8/nesos.nes",
        "open /test_file.txt",
        "dir /edn8",
    ] {
        assert!(trace.contains(step), "missing `{step}` in:\n{trace}");
    }
}

#[test]
fn the_sample_writes_into_a_host_folder_and_nowhere_else() {
    use zax_nes::everdrive::sd::HostCard;
    let base = std::env::temp_dir().join(format!("zax-edio-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let card = HostCard::open(&base.join("sd"), 1 << 20).unwrap();
    let mut core = NesCore::new();
    assert!(core.load_rom(EDIO, "edio.nes").success);
    core.set_everdrive(EverDriveMode::Auto, Box::new(card), "/edio.nes", 0);
    for _ in 0..120 {
        core.run_frame(0);
    }
    assert_eq!(
        std::fs::read(base.join("sd").join("test_file.txt")).unwrap(),
        b"hello text"
    );
    // Nothing but the card's own folder was created.
    let names: Vec<_> = std::fs::read_dir(&base)
        .unwrap()
        .map(|entry| entry.unwrap().file_name())
        .collect();
    assert_eq!(names, ["sd"]);
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn a_state_taken_mid_session_restores_the_cart() {
    let mut card = MemoryCard::new(1 << 20);
    card.insert("EDN8/nesos.nes", b"NES\x1A-the-os-image-");
    let mut core = NesCore::new();
    assert!(core.load_rom(EDIO, "edio.nes").success);
    core.set_everdrive(EverDriveMode::Auto, Box::new(card), "/edio.nes", 0);
    let mut frames = 0;
    while core.everdrive().unwrap().armed().is_none() {
        core.run_frame(0);
        frames += 1;
        assert!(frames < 60, "the sample talks to the cart early");
    }
    let state = core.save_state(false).unwrap();
    for _ in 0..117 {
        core.run_frame(0);
    }
    let reference = core.everdrive().unwrap().trace().len();
    assert!(core.try_load_state(&state, 0).is_ok());
    assert!(core.everdrive().is_some_and(|cart| cart.armed().is_some()));
    for _ in 0..117 {
        core.run_frame(0);
    }
    // The run after the load issued the same commands again (the trace keeps growing).
    assert!(core.everdrive().unwrap().trace().len() > reference);
}

/// Zaxnes's own test ROM (`data/everdrive/src/edtest.s`): its results at `$0301-$0310`, `$03F0`
/// = `$A5` once done, `$03F1` the count.
const EDTEST: &[u8] = include_bytes!("data/everdrive/edtest.nes");

fn run_edtest(card: Box<dyn zax_nes::everdrive::sd::SdBackend>) -> NesCore {
    let mut core = NesCore::new();
    assert!(core.load_rom(EDTEST, "edtest.nes").success);
    core.set_everdrive(EverDriveMode::Auto, card, "/edtest.nes", 1_767_225_600);
    for _ in 0..120 {
        core.run_frame(0);
        if core.read_memory(0x03F0) == 0xA5 {
            break;
        }
    }
    assert_eq!(core.read_memory(0x03F0), 0xA5, "{:?}", core.everdrive().map(|cart| cart.trace()));
    core
}

fn assert_all_pass(core: &NesCore) {
    let count = core.read_memory(0x03F1);
    assert_eq!(count, 16);
    let results: Vec<u8> = (1..=u16::from(count)).map(|n| core.read_memory(0x0300 + n)).collect();
    assert!(
        results.iter().all(|&result| result == 1),
        "test results (1 pass, 2 fail): {results:?}\n{:?}",
        core.everdrive().map(|cart| cart.trace())
    );
}

#[test]
fn the_test_rom_passes_on_a_memory_card() {
    let core = run_edtest(Box::new(MemoryCard::new(1 << 20)));
    assert_all_pass(&core);
}

#[test]
fn the_test_rom_passes_on_a_host_folder_and_escapes_nothing() {
    use zax_nes::everdrive::sd::HostCard;
    let base = std::env::temp_dir().join(format!("zax-edtest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let card = HostCard::open(&base.join("deep").join("sd"), 1 << 20).unwrap();
    let core = run_edtest(Box::new(card));
    assert_all_pass(&core);
    // `zaxtest/../../evil.txt` and `C:/evil.txt` were refused: nothing beside the card.
    assert!(!base.join("deep").join("evil.txt").exists());
    assert!(!base.join("evil.txt").exists());
    assert!(base.join("deep").join("sd").join("zaxtest").is_dir());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn off_leaves_the_sample_without_a_cart() {
    let core = run(EverDriveMode::Off, MemoryCard::new(1 << 20), 60);
    assert!(core.everdrive().is_none());
}

#[test]
fn auto_arms_on_the_library_flush() {
    let core = run(EverDriveMode::Auto, MemoryCard::new(1 << 20), 30);
    assert_eq!(
        core.everdrive().and_then(|cart| cart.armed()),
        Some(ArmReason::Poll),
        "ed_init flushes the FIFO before its first command"
    );
}
