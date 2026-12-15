# EverDrive N8 Pro test ROMs

- `edio.nes`: krikzz's official `edio` sample from `edn8-pro-pub` (MIT, `LICENSE-edn8-pro-pub.txt`).
- `edtest.nes`: Zaxnes's own test ROM, built from `src/edtest.s`:

      cd src
      ca65 edtest.s -o edtest.o
      ld65 -C edtest.cfg edtest.o -o ../edtest.nes

  Sixteen tests (status, system info, clock, registry, two escape attempts, write/read in blocks,
  seek + CRC, file info, folder listing, PRG read through the halt, FIFO loop-back, delete,
  missing file). Results at `$0301-$0310` (1 pass, 2 fail), `$03F0 = $A5` when done.
  `src/font.chr` is the `edio` sample's font (MIT).