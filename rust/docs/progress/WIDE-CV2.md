# Castlevania II (USA): every common widescreen option (2026-12-26)

Owner: "Castlevania 2, j'ai pas les options demandées" (the waivers written in round 3 were not
real impossibilities). Worked in parallel with the CV3 session: branches feat/wide-cv2 (Zaxnes,
C:/zaxbuild/wt-wn-cv2, from feat/wide-new 67e07398) and feat/cv2-wide (packs,
G:/3DSen/wt-cv2-packs, from main 8da9ab9). Test folder G:/3DSen/test-cv2-widescreen.

Facts found (they contradict the old doc):
- the enemies' loop (bank 1 $819E, misread as data in the disassembly) skips only objects hidden
  down (AND #$42): objects past an edge already walk; the old pack drew them all grey;
- kind $0D is a generator (a $0C every 64 frames, on the screen only, $9645); $0C is kept to the
  screen ($03D8 bit 1, removed past [12, 252)); kind $0E's $1A is a part copying its owner's
  status; the dagger lives 32 frames.

Done (pack 493977b, Zaxnes 2106c053):
- margin_freeze (5): made ahead = asleep until the screen's page or a hit; tint only for them;
- margin_freeze_slotless (10): nothing made ahead, pictures of the list's entries (learned looks);
- simon_attacks_4_3 (7): off = whip / sub-weapons hit hidden-across enemies, 9-bit distance;
- margin_edge_spawns (8): kind $0D sends in the wide view, the $0C on its page and kept alive.
- parity: options off, the new pack plays as the old one (RAM equal but $2E and the stack).

Left: other builds of CV2 (A12) as before; merge into feat/wide-new after the CV3 session.
