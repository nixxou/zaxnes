//! Scratch (not committed).
#[test]
#[ignore]
fn probe() {
    let path = std::env::var("PROBE_ROM").unwrap();
    let image = std::fs::read(&path).unwrap();
    let mut core = zax_nes::NesCore::new();
    assert!(core.load_rom(&image, "x.nes").success);
    for f in 0..300 {
        core.run_frame(if f % 120 > 100 && f % 120 < 106 { 0x08 } else { 0 });
        if f % 50 == 0 || f < 3 {
            let c = core.cpu();
            println!("f{f} pc={:04X} a={:02X} jam={} mask={:02X} ctl={:02X}", c.pc, c.a, c.jammed(), core.ppu().mask(), core.ppu().control());
        }
    }
    let pc = core.cpu().pc;
    let mut bytes = String::new();
    for a in pc.wrapping_sub(8)..pc.wrapping_add(16) { bytes += &format!("{:02X} ", core.read_memory(a)); }
    for a in [0x4FF8u16, 0x4FF9, 0x486B, 0x486F, 0x483B, 0x483F, 0x48A4, 0x48A5, 0x4FF5] { print!("{a:04X}={:02X} ", core.read_memory(a)); }
    println!();
    println!("MEM@{:04X} {bytes}", pc.wrapping_sub(8));
}
