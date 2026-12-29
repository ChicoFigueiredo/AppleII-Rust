; boot.s - boot block of the AD8088 MS-DOS base disk (ProDOS volume, blocks 0-1).
;
; The hard disk card's firmware loads block 0 at $0800 and jumps to $0801 with
; X = slot * 16.  This block finds the card's ProDOS block driver ($CnFF), loads
; the second stage (mli.s) from contiguous blocks to $B000 and jumps to it.
; The first block number and the block count are patched by montar.py.
;
; SPDX-License-Identifier: MIT

.setcpu "6502"

CMD     = $42           ; ProDOS block driver parameters
UNIT    = $43
BUF     = $44
BLK     = $46
STAGE2  = $B000
COUT    = $FDED
HOME    = $FC58

.org $0800

        .byte   $01
        stx     unit
        txa
        lsr     a
        lsr     a
        lsr     a
        lsr     a
        ora     #$C0
        sta     get+2           ; page of the card's ROM
        sta     driver+1
get:    lda     $C0FF           ; low byte of the driver entry
        sta     driver

        lda     first
        sta     block
        lda     first+1
        sta     block+1
        lda     #>STAGE2
        sta     page
load:   lda     count
        beq     done
        lda     #1              ; read
        sta     CMD
        lda     unit
        sta     UNIT
        lda     #0
        sta     BUF
        lda     page
        sta     BUF+1
        lda     block
        sta     BLK
        lda     block+1
        sta     BLK+1
        jsr     call
        bcs     error
        inc     page
        inc     page
        inc     block
        bne     :+
        inc     block+1
:       dec     count
        jmp     load

done:   ldx     unit            ; X = slot * 16, A/Y = driver entry
        lda     driver
        ldy     driver+1
        jmp     STAGE2

call:   jmp     (driver)

error:  jsr     HOME
        ldx     #0
:       lda     message,x
        beq     halt
        ora     #$80
        jsr     COUT
        inx
        bne     :-
halt:   jmp     halt

message:
        .byte   "MS-DOS: DISK READ ERROR", 0
driver: .word   0
unit:   .byte   0
page:   .byte   0
block:  .word   0

        .res    $0800 + $1FD - *, 0
first:  .word   0               ; patched: first block of the second stage
count:  .byte   0               ; patched: number of blocks
