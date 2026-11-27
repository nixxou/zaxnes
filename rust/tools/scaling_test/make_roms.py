"""Builds the scaling test ROMs (lot SCALING): an NROM picture of solid tiles, each a different
colour from its four neighbours, and not one pixel of the backdrop colour, so that a screenshot
tells where the picture is, how many console rows and columns it shows and how big each one is.

Usage: python -I make_roms.py <output folder>

Writes "Scaling Test (USA).nes" (NTSC), "Scaling Test (Europe).nes" (PAL) and
"Scaling Test (Russia).nes" (Dendy), NES 2.0 headers giving the timing. Homemade: no licence.

The tile at column c, row r (both counted from 0) is tile 1 + (c + r) % 3 (colour 1, 2 or 3 of its
palette) and palette (c // 2 + r // 2) % 4: two neighbours always differ in colour index, and
the twelve colours are all different. The backdrop (colour 0) is black and shows nowhere in the
picture, only around it.
"""

import sys
from pathlib import Path

# The backdrop, then 4 palettes of 3: twelve colours far apart, none black.
BACKDROP = 0x0F
PALETTES = [
    [0x16, 0x2A, 0x12],  # red, green, blue
    [0x28, 0x24, 0x2C],  # yellow, magenta, cyan
    [0x30, 0x17, 0x1A],  # white, brown, dark green
    [0x13, 0x27, 0x21],  # purple, orange, sky blue
]


def program(data_address):
    """The 6502 code at $C000: palette, nametable, rendering on, an endless loop."""
    lo, hi = data_address & 0xFF, data_address >> 8
    code = bytes(
        [
            0x78,  # SEI
            0xD8,  # CLD
            0xA2, 0xFF, 0x9A,  # LDX #$FF ; TXS
            0xA9, 0x00, 0x8D, 0x00, 0x20,  # LDA #0 ; STA $2000
            0x8D, 0x01, 0x20,  # STA $2001
            0x2C, 0x02, 0x20, 0x10, 0xFB,  # wait: BIT $2002 ; BPL wait
            0x2C, 0x02, 0x20, 0x10, 0xFB,  # wait again (the PPU warms up)
            # The palette at $3F00.
            0xAD, 0x02, 0x20,  # LDA $2002
            0xA9, 0x3F, 0x8D, 0x06, 0x20,  # LDA #$3F ; STA $2006
            0xA9, 0x00, 0x8D, 0x06, 0x20,  # LDA #$00 ; STA $2006
            0xA2, 0x00,  # LDX #0
            0xBD, lo, hi,  # pal: LDA data,X
            0x8D, 0x07, 0x20,  # STA $2007
            0xE8,  # INX
            0xE0, 0x20,  # CPX #32
            0xD0, 0xF5,  # BNE pal
            # The nametable and its attributes at $2000: 1024 bytes after the palette.
            0xAD, 0x02, 0x20,  # LDA $2002
            0xA9, 0x20, 0x8D, 0x06, 0x20,  # LDA #$20 ; STA $2006
            0xA9, 0x00, 0x8D, 0x06, 0x20,  # LDA #$00 ; STA $2006
            0xA9, (data_address + 32) & 0xFF, 0x85, 0x00,  # pointer low
            0xA9, (data_address + 32) >> 8, 0x85, 0x01,  # pointer high
            0xA2, 0x04,  # LDX #4 (pages)
            0xA0, 0x00,  # LDY #0
            0xB1, 0x00,  # byte: LDA ($00),Y
            0x8D, 0x07, 0x20,  # STA $2007
            0xC8,  # INY
            0xD0, 0xF8,  # BNE byte
            0xE6, 0x01,  # INC $01
            0xCA,  # DEX
            0xD0, 0xF3,  # BNE byte
            # Scroll 0, nametable 0, background shown, its left 8 pixels too.
            0xA9, 0x00, 0x8D, 0x05, 0x20, 0x8D, 0x05, 0x20,
            0x8D, 0x00, 0x20,
            0xA9, 0x0A, 0x8D, 0x01, 0x20,
        ]
    )
    loop_address = 0xC000 + len(code)
    return code + bytes([0x4C, loop_address & 0xFF, loop_address >> 8])  # JMP here


def picture():
    """The palette (32 bytes), the 960 tiles and the 64 attribute bytes."""
    palette = []
    for colours in PALETTES:
        palette += [BACKDROP] + colours
    palette += palette  # The sprite palettes, unused.
    tiles = bytes(1 + (c + r) % 3 for r in range(30) for c in range(32))
    attributes = bytearray()
    for block_row in range(8):
        for block_col in range(8):
            byte = 0
            for quadrant, (dy, dx) in enumerate([(0, 0), (0, 1), (1, 0), (1, 1)]):
                c2, r2 = block_col * 2 + dx, block_row * 2 + dy
                byte |= ((c2 + r2) % 4) << (quadrant * 2)
            attributes.append(byte)
    return bytes(palette) + tiles + bytes(attributes)


def chr_rom():
    """Tile 0 empty, tiles 1, 2, 3 solid in colour 1, 2, 3."""
    chr_data = bytearray(8192)
    for tile, (plane0, plane1) in {1: (0xFF, 0x00), 2: (0x00, 0xFF), 3: (0xFF, 0xFF)}.items():
        chr_data[tile * 16 : tile * 16 + 8] = bytes([plane0]) * 8
        chr_data[tile * 16 + 8 : tile * 16 + 16] = bytes([plane1]) * 8
    return bytes(chr_data)


def rom(timing):
    """A 16 KB PRG, 8 KB CHR NROM with a NES 2.0 header of `timing` (0 NTSC, 1 PAL, 3 Dendy)."""
    header = bytearray(b"NES\x1a" + bytes(12))
    header[4], header[5] = 1, 1
    header[7] = 0x08  # NES 2.0
    header[12] = timing
    prg = bytearray(16384)
    data_address = 0xD000
    code = program(data_address)
    prg[0 : len(code)] = code
    data = picture()
    prg[0x1000 : 0x1000 + len(data)] = data
    nmi_irq = 0xC000 + len(code) - 3 + 3  # an RTI after the loop
    prg[nmi_irq - 0xC000] = 0x40
    # Vectors: NMI, RESET, IRQ.
    prg[0x3FFA:0x4000] = bytes(
        [nmi_irq & 0xFF, nmi_irq >> 8, 0x00, 0xC0, nmi_irq & 0xFF, nmi_irq >> 8]
    )
    return bytes(header) + bytes(prg) + chr_rom()


def main():
    out = Path(sys.argv[1] if len(sys.argv) > 1 else ".")
    out.mkdir(parents=True, exist_ok=True)
    for name, timing in [("USA", 0), ("Europe", 1), ("Russia", 3)]:
        path = out / f"Scaling Test ({name}).nes"
        path.write_bytes(rom(timing))
        print(path)


if __name__ == "__main__":
    main()
