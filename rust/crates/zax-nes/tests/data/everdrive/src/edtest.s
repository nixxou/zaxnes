; Zaxnes EverDrive N8 Pro test ROM (lot EVERDRIVE). NROM-128, ca65 (cc65 suite):
;   ca65 edtest.s -o edtest.o && ld65 -C edtest.cfg edtest.o -o ../edtest.nes
; The font is krikzz's `edio/font.chr` (MIT, see ../LICENSE-edn8-pro-pub.txt).
;
; Each test writes its result to RESULTS+n (1 = pass, 2 = fail) and a line "nn OK"/"nn KO" on
; screen; DONE gets $A5 at the end and COUNT the number of tests. The commands follow
; `edio/everdrive.c`, written out by hand so that the ROM needs no C runtime.

FIFO_DATA = $40F0
FIFO_STAT = $40F1
MSTAT     = $40FF
PPUCTRL   = $2000
PPUMASK   = $2001
PPUSTATUS = $2002
PPUSCROLL = $2005
PPUADDR   = $2006
PPUDATA   = $2007

RESULTS   = $0300
DONE      = $03F0
COUNT     = $03F1
BUFFER    = $0400          ; 512 bytes

.segment "ZEROPAGE"
ptr:    .res 2
cnt:    .res 2              ; byte counter inside a transfer
pos:    .res 2              ; position in the 1500-byte pattern
blk:    .res 2              ; current block length
test:   .res 1              ; test number, from 1
line:   .res 2              ; nametable address of the next line
tmp:    .res 1
ok:     .res 1

.segment "HEADER"
.byte "NES", $1A, 1, 1, $00, $00, 0, 0, 0, 0, 0, 0, 0, 0

.segment "CODE"
signature:
.byte "ZAXED"               ; first bytes of PRG, read back through CMD_MEM_RD

; ---------------------------------------------------------------- protocol helpers
; tx: A to the MCU
tx:     sta FIFO_DATA
        rts
; cmd: the header '+', '+'^FF, A, A^FF
cmd:    pha
        lda #'+'
        sta FIFO_DATA
        lda #'+' ^ $FF
        sta FIFO_DATA
        pla
        sta FIFO_DATA
        eor #$FF
        sta FIFO_DATA
        rts
; rx: the next byte from the MCU into A (waits while $40F1 D7 says empty)
rx:     lda FIFO_STAT
        bmi rx
        lda FIFO_DATA
        rts
; status: CMD_STATUS; A = result, carry set when the high byte is not $A5
status: lda #$10
        jsr cmd
        jsr rx
        sta tmp
        jsr rx
        cmp #$A5
        bne @bad
        clc
        lda tmp
        rts
@bad:   sec
        lda tmp
        rts
; txstr: the zero-terminated string at (ptr), length first (u16)
txstr:  ldy #0
@len:   lda (ptr), y
        beq @got
        iny
        bne @len
@got:   tya
        jsr tx
        lda #0
        jsr tx
        ldy #0
@out:   lda (ptr), y
        beq @end
        jsr tx
        iny
        bne @out
@end:   rts
; tx32: the 16-bit value in X (lo), Y (hi) as a u32
tx32:   txa
        jsr tx
        tya
        jsr tx
        lda #0
        jsr tx
        jmp tx
; open: CMD_F_FOPN with mode A and the path at (ptr); A = status
open:   pha
        lda #$C9
        jsr cmd
        pla
        jsr tx
        jsr txstr
        jmp status
; close
close:  lda #$CE
        jsr cmd
        jmp status
; pattern byte at pos: lo ^ hi
pat:    lda pos
        eor pos+1
        rts
incpos: inc pos
        bne :+
        inc pos+1
:       rts
; cnt -= 1, Z set when it reached 0
deccnt: lda cnt
        bne :+
        dec cnt+1
:       dec cnt
        lda cnt
        ora cnt+1
        rts

.macro setptr label
        lda #<label
        sta ptr
        lda #>label
        sta ptr+1
.endmacro

; ---------------------------------------------------------------- results
; pass / fail: record test `test`, print it, next test
pass:   lda #1
        bne record
fail:   lda #2
record: ldx test
        sta RESULTS, x
        sta ok
        lda line+1
        sta PPUADDR
        lda line
        sta PPUADDR
        lda test
        jsr hex2
        lda #' '
        sta PPUDATA
        lda ok
        cmp #1
        bne @ko
        lda #'O'
        sta PPUDATA
        lda #'K'
        sta PPUDATA
        jmp @next
@ko:    lda #'K'
        sta PPUDATA
        lda #'O'
        sta PPUDATA
@next:  clc
        lda line
        adc #32
        sta line
        bcc :+
        inc line+1
:       inc test
        rts
hex2:   pha
        lsr a
        lsr a
        lsr a
        lsr a
        jsr hex1
        pla
        and #$0F
hex1:   cmp #10
        bcc :+
        adc #6
:       adc #'0'
        sta PPUDATA
        rts

; ---------------------------------------------------------------- reset
reset:  sei
        cld
        ldx #$FF
        txs
        lda #0
        sta PPUCTRL
        sta PPUMASK
@w1:    bit PPUSTATUS
        bpl @w1
@w2:    bit PPUSTATUS
        bpl @w2
        ; palette: black background, white text
        lda #$3F
        sta PPUADDR
        lda #0
        sta PPUADDR
        lda #$0F
        sta PPUDATA
        lda #$30
        sta PPUDATA
        ; clear the first nametable
        lda #$20
        sta PPUADDR
        lda #0
        sta PPUADDR
        ldx #4
        ldy #0
@clr:   sta PPUDATA
        iny
        bne @clr
        dex
        bne @clr
        ldx #0
@clrres: sta RESULTS, x
        inx
        bne @clrres
        lda #$62
        sta line
        lda #$20
        sta line+1
        lda #1
        sta test
        jsr run
        lda #0
        sta PPUSCROLL
        sta PPUSCROLL
        lda #$0A
        sta PPUMASK
forever: jmp forever

nmi:
irq:    rti

; ---------------------------------------------------------------- the tests
run:
        ; 1: ed_fifo_flush arms the cart, then the status answers $A5
        lda #0
        jsr tx
        jsr tx
@flush: lda FIFO_STAT
        bmi @flushed
        lda FIFO_DATA
        jmp @flush
@flushed:
        jsr status
        bcs @t1f
        bne @t1f
        jsr pass
        jmp t2
@t1f:   jsr fail

        ; 2: CMD_SYS_INF, sw_ver (bytes 40-41) at least $0215
t2:     lda #$26
        jsr cmd
        ldx #0
@si:    jsr rx
        sta BUFFER, x
        inx
        cpx #64
        bne @si
        lda BUFFER+41
        cmp #$02
        bcc @t2f
        bne @t2p
        lda BUFFER+40
        cmp #$15
        bcc @t2f
@t2p:   jsr pass
        jmp t3
@t2f:   jsr fail

        ; 3: CMD_RTC_GET, a BCD month of 1-12
t3:     lda #$14
        jsr cmd
        ldx #0
@rt:    jsr rx
        sta BUFFER, x
        inx
        cpx #6
        bne @rt
        lda BUFFER+1
        beq @t3f
        cmp #$13
        bcs @t3f
        jsr pass
        jmp t4
@t3f:   jsr fail

        ; 4: registry.bin starts with the ROM's path
t4:     setptr s_registry
        lda #$01
        jsr open
        bne @t4f
        lda #$CA
        jsr cmd
        ldx #32
        ldy #0
        jsr tx32
        jsr rx
        bne @t4f
        ldx #0
@rg:    jsr rx
        sta BUFFER, x
        inx
        cpx #32
        bne @rg
        jsr close
        lda BUFFER
        cmp #'/'
        bne @t4f
        jsr pass
        jmp t5
@t4f:   jsr fail

        ; 5: a path out of the card through `..` is refused (FR_INVALID_NAME)
t5:     setptr s_escape
        lda #$0A               ; FA_WRITE | FA_CREATE_ALWAYS
        jsr open
        cmp #6
        bne @t5f
        jsr pass
        jmp t6
@t5f:   jsr fail

        ; 6: a drive letter is refused
t6:     setptr s_drive
        lda #$0A
        jsr open
        cmp #6
        bne @t6f
        jsr pass
        jmp t7
@t6f:   jsr fail

        ; 7: CMD_F_DIR_MK, made or already there
t7:     lda #$D2
        jsr cmd
        setptr s_dir
        jsr txstr
        jsr status
        beq @t7p
        cmp #8
        bne @t7f
@t7p:   jsr pass
        jmp t8
@t7f:   jsr fail

        ; 8: 1500 bytes written in acknowledged blocks of 1024
t8:     setptr s_file
        lda #$0A
        jsr open
        bne @t8f
        lda #$CC
        jsr cmd
        ldx #<1500
        ldy #>1500
        jsr tx32
        lda #0
        sta pos
        sta pos+1
        ; block 1: 1024
        jsr rx
        bne @t8f
        lda #<1024
        sta cnt
        lda #>1024
        sta cnt+1
@b1:    jsr pat
        jsr tx
        jsr incpos
        jsr deccnt
        bne @b1
        ; block 2: 476
        jsr rx
        bne @t8f
        lda #<476
        sta cnt
        lda #>476
        sta cnt+1
@b2:    jsr pat
        jsr tx
        jsr incpos
        jsr deccnt
        bne @b2
        jsr status
        bne @t8f
        jsr close
        bne @t8f
        jsr pass
        jmp t9
@t8f:   jsr fail

        ; 9: read back in blocks of 512, 512, 476, after CMD_F_AVB says 1500
t9:     setptr s_file
        lda #$01
        jsr open
        bne @t9f
        lda #$D5
        jsr cmd
        jsr rx
        cmp #<1500
        bne @t9f
        jsr rx
        cmp #>1500
        bne @t9f
        ldx #6
@avb:   jsr rx
        dex
        bne @avb
        lda #0
        sta pos
        sta pos+1
        sta ok
        lda #3
        sta tmp
@rb:    lda #<512
        sta blk
        lda #>512
        sta blk+1
        lda tmp
        cmp #1
        bne :+
        lda #<476
        sta blk
        lda #>476
        sta blk+1
:       lda #$CA
        jsr cmd
        ldx blk
        ldy blk+1
        jsr tx32
        jsr rx
        bne @t9f
        lda blk
        sta cnt
        lda blk+1
        sta cnt+1
@rbyte: jsr rx
        sta BUFFER
        jsr pat
        cmp BUFFER
        beq :+
        inc ok
:       jsr incpos
        jsr deccnt
        bne @rbyte
        dec tmp
        bne @rb
        lda ok
        bne @t9f
        jsr pass
        jmp t10
@t9f:   jsr fail

        ; 10: CMD_F_FPTR 1000, then the CRC-32 of the last 500 bytes
t10:    lda #$CF
        jsr cmd
        ldx #<1000
        ldy #>1000
        jsr tx32
        jsr status
        bne @t10f
        lda #$D1
        jsr cmd
        ldx #<500
        ldy #>500
        jsr tx32
        ldx #0
        ldy #0
        jsr tx32
        jsr rx
        bne @t10f
        ldx #0
@crc:   jsr rx
        cmp crc_expected, x
        bne @t10f
        inx
        cpx #4
        bne @crc
        jsr close
        jsr pass
        jmp t11
@t10f:  jsr fail

        ; 11: CMD_F_FINFO gives the size
t11:    lda #$D0
        jsr cmd
        setptr s_file
        jsr txstr
        jsr rx
        bne @t11f
        ldx #0
@fi:    jsr rx
        sta BUFFER, x
        inx
        cpx #9
        bne @fi
        jsr rx
        sta tmp
        jsr rx
        ldx tmp
@fin:   jsr rx
        dex
        bne @fin
        lda BUFFER
        cmp #<1500
        bne @t11f
        lda BUFFER+1
        cmp #>1500
        bne @t11f
        jsr pass
        jmp t12
@t11f:  jsr fail

        ; 12: the folder lists data.bin
t12:    lda #$C5
        jsr cmd
        lda #1
        jsr tx
        setptr s_dir
        jsr txstr
        jsr status
        bne @t12f
        lda #$C6
        jsr cmd
        jsr rx
        sta tmp
        jsr rx
        lda tmp
        beq @t12f
        ; CMD_F_DIR_GET: start 0, amount 1, names cut at 16
        lda #$C8
        jsr cmd
        lda #0
        jsr tx
        jsr tx
        lda #1
        jsr tx
        lda #0
        jsr tx
        lda #16
        jsr tx
        lda #0
        jsr tx
        jsr rx
        bne @t12f
        ldx #0
@dr:    jsr rx
        inx
        cpx #9
        bne @dr
        jsr rx
        sta tmp
        jsr rx
        ldx #0
@dn:    jsr rx
        sta BUFFER, x
        inx
        cpx tmp
        bne @dn
        lda tmp
        cmp #8
        bne @t12f
        ldx #7
@dc:    lda BUFFER, x
        ora #$20
        cmp s_name, x
        bne @t12f
        dex
        bpl @dc
        jsr pass
        jmp t13
@t12f:  jsr fail

        ; 13: CMD_MEM_RD of PRG, through the halt, gives the signature
t13:    lda #$19
        jsr cmd
        ldx #0
        ldy #0
        jsr tx32
        ldx #5
        ldy #0
        jsr tx32
        lda #$02
        sta MSTAT
        lda #0
        sta FIFO_DATA
@halt:  lda MSTAT
        sta tmp
        lda MSTAT
        eor #$08
        cmp tmp
        bne @halt
        and #$F2
        cmp #$A0
        bne @halt
        ldx #0
@mr:    jsr rx
        cmp signature, x
        bne @t13f
        inx
        cpx #5
        bne @mr
        jsr pass
        jmp t14
@t13f:  jsr fail

        ; 14: CMD_FIFO_WR loops back
t14:    lda #$23
        jsr cmd
        lda #2
        jsr tx
        lda #0
        jsr tx
        lda #'Z'
        jsr tx
        lda #'X'
        jsr tx
        jsr rx
        cmp #'Z'
        bne @t14f
        jsr rx
        cmp #'X'
        bne @t14f
        jsr pass
        jmp t15
@t14f:  jsr fail

        ; 15: CMD_F_DEL, then the file is gone
t15:    lda #$D3
        jsr cmd
        setptr s_file
        jsr txstr
        jsr status
        bne @t15f
        lda #$D0
        jsr cmd
        setptr s_file
        jsr txstr
        jsr rx
        cmp #4
        bne @t15f
        jsr pass
        jmp t16
@t15f:  jsr fail

        ; 16: a missing file cannot be opened for reading (FR_NO_FILE)
t16:    setptr s_missing
        lda #$01
        jsr open
        cmp #4
        bne @t16f
        jsr pass
        jmp finish
@t16f:  jsr fail

finish: lda test
        sec
        sbc #1
        sta COUNT
        lda #$A5
        sta DONE
        rts

s_registry: .byte "EDN8/sysdata/registry.bin", 0
s_escape:   .byte "zaxtest/../../evil.txt", 0
s_drive:    .byte "C:/evil.txt", 0
s_dir:      .byte "zaxtest", 0
s_file:     .byte "zaxtest/data.bin", 0
s_missing:  .byte "zaxtest/missing.bin", 0
s_name:     .byte "data.bin"
crc_expected: .byte $DE, $3B, $8F, $7E

.segment "VECTORS"
.word nmi, reset, irq

.segment "CHARS"
.incbin "font.chr"
