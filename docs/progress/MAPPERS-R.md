# MAPPERS-R — the mappers NintendulatorNRS runs and Zaxnes does not (owner request, 2026-12-10)

Reference: NintendulatorNRS sources of 2026-11-06 (GPL-2, the owner's archive, read not copied),
`G:/3DSen/cleanroom/nintendulatornrs/src/src-mappers/src/iNES/`. Same rules as MAPPERS-P: one
`board-xxx` feature per board (`docs/review/BOARD-FEATURES.md`), approximations in
`docs/review/FIDELITY-LEADS.md`, safe Rust, perf measured per batch with clean builds, commit
often, never push or merge.

## Perf (602, 514, 169)

`cleanroom/verify/rust-v2/cgmr.sh`, 300 frames of the five reference games, clean builds of
46ea4b0a (the UM6578 lot) and 3092b712 (`um6578/compare-r.txt`): `core` and `apu` **+0.000 %** on
all five; `total` -0.004 % to +0.009 % (the Lua hooks' and the convert stage's usual noise).

## Resume note

Next step: the first row of the table below whose state is empty, in the order of the plan.

## Inventory (2026-12-10)

NRS implements 594 numbers, Zaxnes 420; **181 missing**. 130 have no game in nes20db 2021-12-25
(later boards); the other 51 hold 103 games: 54 plug-and-play, 22 multicarts.

Plan:
1. The plain multicarts and bootlegs (one discrete latch or an MMC3 outer bank): fit the
   existing `MultiP` / `Mmc3P` / `LatchMulti` families, a batch of several at a time.
2. UMC UM6578 (405, 600-602; 12 games, City Patrolman with its gun): a console of its own
   (8 KiB RAM, 10 KiB VRAM, 64-colour palette, DMA): a CORE lot, ask the owner first.
3. VT32 / VT369 / VT42xx / Lexibook (296, 270, 408, 423-427): the VT03 OneBus family taken
   further (`one_bus.rs`), the largest piece.

| mapper | NRS source | games | e.g. | state |
| ---: | --- | ---: | --- | --- |
| 423 | `mapper423.cpp` | 14 | dreamGEAR My Arcade Portable Gaming System with 14 | |
| 405 | `mapper405.cpp` | 12 | City Patrolman.nes | done (lot UM6578, `rust/docs/progress/UM6578.md`) |
| 296 | `mapper296.cpp` | 6 | dreamGEAR My Arcade Data East Classics Pixel Playe | |
| 270 | `mapper270.cpp` | 5 | BittBoy 300-in-1.nes | |
| 515 | `mapper515.cpp` | 5 | Family 노래방 - Carol 모음집 16 (DS-H355).nes | |
| 419 | `mapper419.cpp` | 4 | Game Sporz Wireless Boxing.nes | |
| 427 | `mapper427.cpp` | 4 | Lexibook Cyber Arcade Pocket (JL1895).nes | |
| 439 | `mapper439.cpp` | 4 | (DS-05) 4-in-1.nes | |
| 425 | `mapper425.cpp` | 3 | dreamGEAR My Arcade Retro Arcade Machine X - 300 H | |
| 424 | `mapper424.cpp` | 2 | Lexibook Retro TV Game Console - 300 Games.nes | |
| 426 | `mapper426.cpp` | 2 | Cheertone Gaming Tech CT-885.nes | |
| 445 | `mapper445.cpp` | 2 | (BD021) Super 4-in-1.nes | |
| 449 | `mapper449.cpp` | 2 | Super Games King.nes | |
| 124 | `mapper124.cpp` | 1 | Super Game Mega Type III.nes | |
| 127 | `mapper127.cpp` | 1 | Double Dragon II꞉ The Revenge.nes | |
| 128 | `mapper128.cpp` | 1 | (EK-003) 1994 Super HiK 4-in-1 - 新系列北斗神拳II 組合卡.nes | |
| 186 | `mapper186.cpp` | 1 | 福武書店 StudyBox SBX-01.nes | |
| 277 | `mapper277.cpp` | 1 | Sane Ting 6-in-1.nes | |
| 326 | `mapper326.cpp` | 1 | 魂斗羅.nes | |
| 330 | `mapper330.cpp` | 1 | 三国志 III꞉ 覇王の大陸.nes | |
| 364 | `mapper364.cpp` | 1 | (晶太 JY-007) 1994 Super HiK 3-in-1.nes | |
| 365 | `mapper365.cpp` | 1 | Asder PC-95 (Polish).nes | |
| 376 | `mapper376.cpp` | 1 | (晶太 JY-041) 1996 大金鋼專輯 8-in-1.nes | |
| 383 | `mapper383.cpp` | 1 | (晶太 JY-014) 1995 Soccer 6-in-1 - 足球小将專輯.nes | |
| 385 | `mapper385.cpp` | 1 | (NTDEC) 5-in-1 (1990).nes | done (batch 1, `MultiP`) |
| 391 | `mapper391.cpp` | 1 | (BS-110 PCB) 55000000-in-1.nes | |
| 402 | `mapper402.cpp` | 1 | Olympic Games 22-in-1.nes | |
| 407 | `mapper407.cpp` | 1 | Win, Lose or Draw.nes | |
| 408 | `mapper408.cpp` | 1 | Konami Collector's Series꞉ Arcade Advanced.nes | |
| 418 | `mapper418.cpp` | 1 | Highway Star (LH42).nes | |
| 430 | `mapper430.cpp` | 1 | (E-005) 1995 新系列超強特卡 4-in-1.nes | |
| 440 | `mapper440.cpp` | 1 | Sonic REC-9388.nes | |
| 441 | `mapper441.cpp` | 1 | (MK-412) 1996 Power Rangers V 4-in-1.nes | |
| 444 | `mapper444.cpp` | 1 | (Realtec CA-005) Super 8000-in-1.nes | |
| 448 | `mapper448.cpp` | 1 | Super 6-in-1 (830768C PCB).nes | |
| 450 | `mapper450.cpp` | 1 | (晶太 JY-049) 1996 Super HiK 4-in-1 - 新系列瑪莉13代組合卡.ne | |
| 453 | `mapper453.cpp` | 1 | (DG002) 3-in-1 1995 World Competitive Champion Edi | |
| 454 | `mapper454.cpp` | 1 | (K-3017) 100-in-1+Contra 24-in-1.nes | |
| 500 | `mapper500.cpp` | 1 | (Yhc-000) Super Game 16-in-1.nes | |
| 501 | `mapper501.cpp` | 1 | (Yhc-001) Super Game 7-in-1.nes | |
| 502 | `mapper502.cpp` | 1 | (Yhc-002) Super Game 10-in-1.nes | |
| 514 | `mapper514.cpp` | 1 | 小霸王 卡拉OK.nes | done (`MiscN` M514; the owner's dump, header 168, draws its menu) |
| 523 | `mapper176.cpp` | 1 | 封神榜꞉ 伏魔三太子哪吒.nes | |
| 531 | `mapper531.cpp` | 1 | 리틀-킴 PC-95-KO01.nes | |
| 533 | `mapper533.cpp` | 1 | 動動腦 II꞉ 國中英文(一).nes | |
| 535 | `mapper535.cpp` | 1 | 謎の村雨城 (LH53).nes | |
| 542 | `mapper542.cpp` | 1 | 毛泽东诞辰꞉ 一百周年纪念 1893-1993.nes | |
| 544 | `mapper544.cpp` | 1 | 覇王的大陸 - 中文加强版.nes | |
| 548 | `mapper548.cpp` | 1 | Armanaの奇跡 (CTC-15).nes | |
| 549 | `mapper549.cpp` | 1 | 迷宮寺院 Dabava (KS-7016B).nes | |
| 553 | `mapper553.cpp` | 1 | 動動腦 1.nes | |
| 135 | `mapper141.cpp` | 0 |  | done, untested (lot MAPPERS-U: the 8259A of 141) |
| 169 | `mapper169.cpp` | 0 | the owner's Yuxing dumps (`YX-*`, header 72) | done (`yuxing.rs`): YX-98, YX-D and YX-F boot to their menus with a 169 header; YX-98's WPS lists a disk's directory (`machine_probe`); the app types on its keyboard and has a floppy drive panel (Controls, keyboard section, `floppies` folder) |
| 239 | `mapper239.cpp` | 0 |  | |
| 257 | `mapper257.cpp` | 0 |  | |
| 273 | `mapper273.cpp` | 0 |  | |
| 280 | `mapper280.cpp` | 0 |  | |
| 293 | `mapper293.cpp` | 0 |  | |
| 294 | `mapper294.cpp` | 0 |  | |
| 310 | `mapper310.cpp` | 0 |  | |
| 321 | `mapper321.cpp` | 0 |  | |
| 363 | `mapper363.cpp` | 0 |  | |
| 371 | `mapper371.cpp` | 0 |  | |
| 373 | `mapper373.cpp` | 0 |  | |
| 378 | `mapper378.cpp` | 0 |  | |
| 379 | `mapper379.cpp` | 0 |  | |
| 392 | `mapper392.cpp` | 0 |  | |
| 435 | `mapper435.cpp` | 0 |  | |
| 443 | `mapper443.cpp` | 0 |  | |
| 459 | `mapper459.cpp` | 0 |  | |
| 460 | `mapper460.cpp` | 0 |  | |
| 462 | `mapper462.cpp` | 0 |  | |
| 463 | `mapper463.cpp` | 0 |  | |
| 464 | `mapper464.cpp` | 0 |  | |
| 465 | `mapper465.cpp` | 0 |  | |
| 466 | `mapper466.cpp` | 0 |  | |
| 467 | `mapper467.cpp` | 0 |  | |
| 468 | `mapper468.cpp` | 0 |  | |
| 469 | `mapper469.cpp` | 0 |  | |
| 470 | `mapper470.cpp` | 0 |  | |
| 472 | `mapper472.cpp` | 0 |  | |
| 473 | `mapper473.cpp` | 0 |  | |
| 474 | `mapper474.cpp` | 0 |  | |
| 475 | `mapper475.cpp` | 0 |  | |
| 476 | `mapper476.cpp` | 0 |  | |
| 477 | `mapper477.cpp` | 0 |  | |
| 478 | `mapper478.cpp` | 0 |  | |
| 479 | `mapper479.cpp` | 0 |  | |
| 480 | `mapper480.cpp` | 0 |  | |
| 482 | `mapper482.cpp` | 0 |  | |
| 483 | `mapper483.cpp` | 0 |  | |
| 484 | `mapper484.cpp` | 0 |  | |
| 485 | `mapper485.cpp` | 0 |  | |
| 486 | `mapper486.cpp` | 0 |  | |
| 488 | `mapper488.cpp` | 0 |  | |
| 490 | `mapper490.cpp` | 0 |  | |
| 491 | `mapper491.cpp` | 0 |  | |
| 493 | `mapper493.cpp` | 0 |  | |
| 494 | `mapper494.cpp` | 0 |  | |
| 495 | `mapper495.cpp` | 0 |  | |
| 496 | `mapper496.cpp` | 0 |  | |
| 497 | `mapper497.cpp` | 0 |  | |
| 498 | `mapper498.cpp` | 0 |  | |
| 504 | `mapper504.cpp` | 0 |  | |
| 505 | `mapper505.cpp` | 0 |  | |
| 506 | `mapper506.cpp` | 0 |  | |
| 507 | `mapper507.cpp` | 0 |  | |
| 520 | `mapper520.cpp` | 0 |  | |
| 537 | `mapper537.cpp` | 0 |  | |
| 545 | `mapper545.cpp` | 0 |  | |
| 546 | `mapper546.cpp` | 0 |  | |
| 563 | `mapper563.cpp` | 0 |  | |
| 565 | `mapper565.cpp` | 0 |  | |
| 566 | `mapper566.cpp` | 0 |  | |
| 567 | `mapper567.cpp` | 0 |  | |
| 569 | `mapper569.cpp` | 0 |  | |
| 570 | `mapper570.cpp` | 0 |  | |
| 571 | `mapper571.cpp` | 0 |  | |
| 572 | `mapper572.cpp` | 0 |  | |
| 575 | `mapper575.cpp` | 0 |  | |
| 576 | `mapper576.cpp` | 0 |  | |
| 577 | `mapper577.cpp` | 0 |  | |
| 578 | `mapper578.cpp` | 0 |  | |
| 580 | `mapper580.cpp` | 0 |  | |
| 582 | `mapper582.cpp` | 0 |  | |
| 585 | `mapper585.cpp` | 0 |  | |
| 589 | `mapper589.cpp` | 0 |  | |
| 590 | `mapper590.cpp` | 0 |  | |
| 591 | `mapper591.cpp` | 0 |  | |
| 592 | `mapper592.cpp` | 0 |  | |
| 593 | `mapper593.cpp` | 0 |  | |
| 594 | `mapper594.cpp` | 0 |  | |
| 595 | `mapper595.cpp` | 0 |  | |
| 596 | `mapper596.cpp` | 0 |  | |
| 597 | `mapper597.cpp` | 0 |  | |
| 598 | `mapper598.cpp` | 0 |  | |
| 599 | `mapper599.cpp` | 0 |  | |
| 600 | `mapper600.cpp` | 0 |  | done (lot UM6578) |
| 601 | `mapper601.cpp` | 0 |  | done (lot UM6578) |
| 602 | `mapper602.cpp` | 0 |  | machine done, BIOS dump corrupt, speech left (lot UM6578 step 7) |
| 603 | `mapper603.cpp` | 0 |  | |
| 604 | `mapper604.cpp` | 0 |  | |
| 605 | `mapper605.cpp` | 0 |  | |
| 606 | `mapper606.cpp` | 0 |  | |
| 607 | `mapper607.cpp` | 0 |  | |
| 608 | `mapper608.cpp` | 0 |  | |
| 609 | `mapper609.cpp` | 0 |  | |
| 610 | `mapper610.cpp` | 0 |  | |
| 611 | `mapper611.cpp` | 0 |  | |
| 612 | `mapper612.cpp` | 0 |  | |
| 613 | `mapper613.cpp` | 0 |  | |
| 614 | `mapper614.cpp` | 0 |  | |
| 615 | `mapper615.cpp` | 0 |  | |
| 616 | `mapper616.cpp` | 0 |  | |
| 617 | `mapper617.cpp` | 0 |  | |
| 618 | `mapper618.cpp` | 0 |  | |
| 619 | `mapper619.cpp` | 0 |  | |
| 620 | `mapper620.cpp` | 0 |  | |
| 621 | `mapper621.cpp` | 0 |  | |
| 622 | `mapper622.cpp` | 0 |  | |
| 623 | `mapper623.cpp` | 0 |  | |
| 624 | `mapper624.cpp` | 0 |  | |
| 625 | `mapper625.cpp` | 0 |  | |
| 626 | `mapper626.cpp` | 0 |  | |
| 627 | `mapper627.cpp` | 0 |  | |
| 628 | `mapper628.cpp` | 0 |  | |
| 629 | `mapper629.cpp` | 0 |  | |
| 630 | `mapper630.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 631 | `mapper631.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 632 | `mapper632.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 633 | `mapper633.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 634 | `mapper634.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 635 | `mapper635.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 636 | `mapper636.cpp` | 0 |  | |
| 637 | `mapper637.cpp` | 0 |  | |
| 638 | `mapper638.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 639 | `mapper639.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 640 | `mapper640.cpp` | 0 |  | done, untested (lot MAPPERS-U, no dump) |
| 761 | `mapper761.cpp` | 0 |  | left out (copier with a floppy drive and BIOS, preliminary in NRS) |
| 767 | `mapper767.cpp` | 0 |  | |
| 800 | `mapper800.cpp` | 0 |  | |
