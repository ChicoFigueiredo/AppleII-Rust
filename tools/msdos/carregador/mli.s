; mli.s - second stage of the AD8088 MS-DOS base disk: a small replacement for
; the part of the ProDOS MLI that the 6502 bridge of the port uses, on top of
; the block driver of the hard disk card.
;
; Calls (JSR $BF00 / .byte command / .word parameters): OPEN $C8, READ $CA,
; WRITE $CB, CLOSE $CC, SET_MARK $CE, GET_EOF $D1, GET_TIME $82, QUIT $65.
; Every other command returns error $01.  Only files in the volume directory;
; WRITE cannot make a file longer.  Written from the published interface of the
; MLI and of the ProDOS volume format; it has no code from Apple.
;
; SPDX-License-Identifier: MIT

.setcpu "6502"
.macpack longbranch

; Zero page: $40-$4F belongs to the MLI (the bridge stays out of it).
PARM    = $40           ; parameter list of the call
CMD     = $42           ; block driver: command, unit, buffer, block
UNIT    = $43
BUF     = $44
BLK     = $46
RET     = $48           ; return address
USER    = $4A           ; caller's data pointer
SRC     = $4C
DST     = $4E

MLI     = $BF00
DATETIME = $BF90        ; date and time words; zero = no clock
BRIDGE  = $0800
FILEBUF = $2000         ; unused buffer handed to OPEN
BRIDGE_MAX = $1800

IDX     = $B800         ; cached index block
MASTER  = $BA00         ; cached master index block
DATA    = $BC00         ; bounce block for partial transfers
DIR     = DATA          ; directory blocks are only read by OPEN

SOFTEV  = $03F2
PWREDUP = $03F4
KBD     = $C000
KBDSTRB = $C010
COUT    = $FDED
HOME    = $FC58
SETVID  = $FE93
SETKBD  = $FE89

ERR_CALL    = $01
ERR_IO      = $27
ERR_PATH    = $40
ERR_FULL    = $42
ERR_REF     = $43
ERR_FOUND   = $46
ERR_NOSPACE = $48
ERR_EOF     = $4C
ERR_POS     = $4D

FILES   = 8

.org $B000

; ---------------------------------------------------------------
; Start: X = slot * 16, A/Y = entry of the block driver.
; ---------------------------------------------------------------
start:  cld
        sta     driver
        sty     driver+1
        stx     slotunit

        ; The bridge selects the language card RAM between calls to the ROM; make it a copy of
        ; the ROM so that the vectors stay valid there.
        lda     $C081           ; read ROM, write RAM (two reads)
        lda     $C081
        lda     #0
        sta     SRC
        lda     #$D0
        sta     SRC+1
        ldy     #0
@copy:  lda     (SRC),y
        sta     (SRC),y
        iny
        bne     @copy
        inc     SRC+1
        bne     @copy
        lda     $C082           ; read ROM, RAM write protected

        lda     #$4C            ; JMP
        sta     MLI
        lda     #<mli
        sta     MLI+1
        lda     #>mli
        sta     MLI+2
        lda     #0
        ldx     #3
@clk:   sta     DATETIME,x
        dex
        bpl     @clk
        ldx     #FILES-1
@ftab:  sta     used,x
        dex
        bpl     @ftab
        sta     idx_tag
        sta     idx_tag+1
        sta     mst_tag
        sta     mst_tag+1

        jsr     MLI
        .byte   $C8
        .word   open_p
        bcs     fail
        lda     open_p+5
        sta     read_p+1
        sta     close_p+1
        jsr     MLI
        .byte   $CA
        .word   read_p
        bcs     fail
        jsr     MLI
        .byte   $CC
        .word   close_p
        jmp     BRIDGE

fail:   pha
        lda     #<msg_fail
        ldx     #>msg_fail
        jsr     print
        pla
        jsr     hex
@halt:  jmp     @halt

open_p: .byte   3
        .word   bridge_path, FILEBUF
        .byte   0
read_p: .byte   4, 0
        .word   BRIDGE, BRIDGE_MAX, 0
close_p:
        .byte   1, 0

bridge_path:
        .byte   19, "/MSDOS/MSDOS.BRIDGE"

; ---------------------------------------------------------------
; MLI entry
; ---------------------------------------------------------------
mli:    stx     save_x
        sty     save_y
        pla
        sta     RET
        pla
        sta     RET+1
        ldy     #1
        lda     (RET),y
        sta     command
        iny
        lda     (RET),y
        sta     PARM
        iny
        lda     (RET),y
        sta     PARM+1
        lda     RET
        clc
        adc     #3
        tax
        lda     RET+1
        adc     #0
        pha
        txa
        pha
        lda     command
        cmp     #$C8
        bne     :+
        jsr     do_open
        jmp     exit
:       cmp     #$CA
        bne     :+
        lda     #1              ; block driver command of this transfer
        jsr     do_rw
        jmp     exit
:       cmp     #$CB
        bne     :+
        lda     #2
        jsr     do_rw
        jmp     exit
:       cmp     #$CC
        bne     :+
        jsr     do_close
        jmp     exit
:       cmp     #$CE
        bne     :+
        jsr     do_set_mark
        jmp     exit
:       cmp     #$D1
        bne     :+
        jsr     do_get_eof
        jmp     exit
:       cmp     #$82
        bne     :+
        lda     #0              ; no clock: the date stays zero
        jmp     exit
:       cmp     #$65
        bne     :+
        jmp     do_quit
:       lda     #ERR_CALL
exit:   ldx     save_x
        ldy     save_y
        cmp     #1              ; carry set on error
        rts

; ---------------------------------------------------------------
; OPEN: find the file in the volume directory.
; ---------------------------------------------------------------
do_open:
        ldy     #1
        lda     (PARM),y
        sta     SRC
        iny
        lda     (PARM),y
        sta     SRC+1
        ldy     #0
        lda     (SRC),y
        sta     pathlen
        jeq     bad_path
        ldx     #0              ; X = first character of the file name - 1
        iny
        lda     (SRC),y
        cmp     #'/'
        bne     @name
        ; "/VOLUME/NAME": skip the volume name.
@skip:  iny
        cpy     pathlen
        jcs     bad_path
        lda     (SRC),y
        cmp     #'/'
        bne     @skip
        tya
        tax
@name:  stx     nameofs
        lda     pathlen
        sec
        sbc     nameofs
        jeq     bad_path
        cmp     #16
        jcs     bad_path
        sta     namelen
        ; SRC + 1 + nameofs = first character of the name
        lda     nameofs
        sec
        adc     SRC
        sta     SRC
        bcc     :+
        inc     SRC+1
:
        lda     #2              ; volume directory key block
        sta     dirblk
        lda     #0
        sta     dirblk+1
@block: lda     dirblk
        ldx     dirblk+1
        ldy     #>DIR
        jsr     read_block
        bcs     @io
        lda     #<(DIR+4)
        sta     DST
        lda     #>(DIR+4)
        sta     DST+1
        lda     #13
        sta     entries
@entry: ldy     #0
        lda     (DST),y
        cmp     #$10            ; deleted or empty
        bcc     @next
        cmp     #$D0            ; directories and headers
        bcs     @next
        and     #$0F
        cmp     namelen
        bne     @next
        ldy     #0
@cmp:   cpy     namelen
        beq     @found
        lda     (SRC),y
        iny
        cmp     (DST),y
        beq     @cmp
@next:  lda     DST
        clc
        adc     #$27
        sta     DST
        bcc     :+
        inc     DST+1
:       dec     entries
        bne     @entry
        lda     DIR+2           ; next directory block
        sta     dirblk
        lda     DIR+3
        sta     dirblk+1
        ora     dirblk
        bne     @block
        lda     #ERR_FOUND
        rts
@io:    lda     #ERR_IO
        rts

@found: ldx     #0
@free:  lda     used,x
        beq     @take
        inx
        cpx     #FILES
        bcc     @free
        lda     #ERR_FULL
        rts
@take:  ldy     #0
        lda     (DST),y
        lsr     a
        lsr     a
        lsr     a
        lsr     a
        sta     used,x          ; storage type: 1 seedling, 2 sapling, 3 tree
        ldy     #$11
        lda     (DST),y
        sta     key_lo,x
        iny
        lda     (DST),y
        sta     key_hi,x
        ldy     #$15
        lda     (DST),y
        sta     eof0,x
        iny
        lda     (DST),y
        sta     eof1,x
        iny
        lda     (DST),y
        sta     eof2,x
        lda     #0
        sta     mark0,x
        sta     mark1,x
        sta     mark2,x
        inx
        txa
        ldy     #5
        sta     (PARM),y        ; reference number
        lda     #0
        rts

bad_path:
        lda     #ERR_PATH
        rts

; ---------------------------------------------------------------
; X = file of the reference number in the parameter list; carry set if not open.
; ---------------------------------------------------------------
find_ref:
        ldy     #1
        lda     (PARM),y
        sec
        sbc     #1
        cmp     #FILES
        bcs     @no
        tax
        lda     used,x
        beq     @no
        clc
        rts
@no:    sec
        rts

no_ref: lda     #ERR_REF
        rts

do_close:
        ldy     #1
        lda     (PARM),y
        beq     @all
        jsr     find_ref
        bcs     no_ref
        lda     #0
        sta     used,x
        rts
@all:   ldx     #FILES-1
:       sta     used,x
        dex
        bpl     :-
        rts

do_get_eof:
        jsr     find_ref
        bcs     no_ref
        ldy     #2
        lda     eof0,x
        sta     (PARM),y
        iny
        lda     eof1,x
        sta     (PARM),y
        iny
        lda     eof2,x
        sta     (PARM),y
        lda     #0
        rts

do_set_mark:
        jsr     find_ref
        bcs     no_ref
        ldy     #2              ; eof - new mark must not borrow
        lda     eof0,x
        sec
        sbc     (PARM),y
        iny
        lda     eof1,x
        sbc     (PARM),y
        iny
        lda     eof2,x
        sbc     (PARM),y
        bcc     @past
        ldy     #2
        lda     (PARM),y
        sta     mark0,x
        iny
        lda     (PARM),y
        sta     mark1,x
        iny
        lda     (PARM),y
        sta     mark2,x
        lda     #0
        rts
@past:  lda     #ERR_POS
        rts

; ---------------------------------------------------------------
; READ (A = 1) and WRITE (A = 2).
; ---------------------------------------------------------------
do_rw:  sta     rw
        jsr     find_ref
        bcs     no_ref
        stx     file
        ldy     #2
        lda     (PARM),y
        sta     USER
        iny
        lda     (PARM),y
        sta     USER+1
        iny
        lda     (PARM),y
        sta     left
        iny
        lda     (PARM),y
        sta     left+1
        lda     #0
        sta     done
        sta     done+1

        lda     eof0,x          ; avail = eof - mark
        sec
        sbc     mark0,x
        sta     avail
        lda     eof1,x
        sbc     mark1,x
        sta     avail+1
        lda     eof2,x
        sbc     mark2,x
        bne     @fits           ; more than 64 KB ahead
        lda     avail
        cmp     left
        lda     avail+1
        sbc     left+1
        bcs     @fits
        lda     rw              ; the transfer passes the end of the file
        cmp     #2
        bne     @short
        lda     #ERR_NOSPACE
        rts
@short: lda     avail
        sta     left
        ora     avail+1
        bne     :+
        ldy     #6              ; nothing left: end of file
        lda     #0
        sta     (PARM),y
        iny
        sta     (PARM),y
        lda     #ERR_EOF
        rts
:       lda     avail+1
        sta     left+1

@fits:
rw_loop:
        lda     left
        ora     left+1
        bne     :+
        jmp     finish
:       jsr     map             ; disk block of the mark
        jcs     io_error
        ldx     file
        lda     mark0,x         ; offset in the block
        sta     offset
        lda     mark1,x
        and     #1
        sta     offset+1
        ora     offset
        bne     @part
        lda     left+1
        cmp     #2
        bcc     @part

        ; A whole block, straight to or from the caller's memory.
        lda     #0
        sta     chunk
        lda     #2
        sta     chunk+1
        lda     USER
        sta     BUF
        lda     USER+1
        sta     BUF+1
        lda     rw
        jsr     block_io
        jcs     io_error
        jmp     advance

        ; Part of a block: through the bounce buffer.
@part:  lda     #0              ; chunk = min(512 - offset, left)
        sec
        sbc     offset
        sta     chunk
        lda     #2
        sbc     offset+1
        sta     chunk+1
        lda     left
        cmp     chunk
        lda     left+1
        sbc     chunk+1
        bcs     :+
        lda     left
        sta     chunk
        lda     left+1
        sta     chunk+1
:       lda     blockno
        ldx     blockno+1
        ldy     #>DATA
        jsr     read_block
        jcs     io_error
        lda     #<DATA
        clc
        adc     offset
        sta     SRC
        lda     #>DATA
        adc     offset+1
        sta     SRC+1
        lda     USER
        sta     DST
        lda     USER+1
        sta     DST+1
        lda     rw
        cmp     #2
        bne     @copy
        lda     SRC             ; write: the caller's memory into the block
        ldx     DST
        sta     DST
        stx     SRC
        lda     SRC+1
        ldx     DST+1
        sta     DST+1
        stx     SRC+1
@copy:  jsr     copy
        lda     rw
        cmp     #2
        bne     advance
        lda     #<DATA
        sta     BUF
        lda     #>DATA
        sta     BUF+1
        lda     #2
        jsr     block_io
        bcs     io_error

advance:
        ldx     file
        lda     mark0,x
        clc
        adc     chunk
        sta     mark0,x
        lda     mark1,x
        adc     chunk+1
        sta     mark1,x
        bcc     :+
        inc     mark2,x
:       lda     USER
        clc
        adc     chunk
        sta     USER
        lda     USER+1
        adc     chunk+1
        sta     USER+1
        lda     done
        clc
        adc     chunk
        sta     done
        lda     done+1
        adc     chunk+1
        sta     done+1
        lda     left
        sec
        sbc     chunk
        sta     left
        lda     left+1
        sbc     chunk+1
        sta     left+1
        jmp     rw_loop

io_error:
        lda     #ERR_IO
        rts

finish: ldy     #6
        lda     done
        sta     (PARM),y
        iny
        lda     done+1
        sta     (PARM),y
        lda     #0
        rts

; Copies `chunk` bytes (1-511) from SRC to DST.
copy:   ldy     #0
        lda     chunk+1
        beq     @rest
:       lda     (SRC),y
        sta     (DST),y
        iny
        bne     :-
        inc     SRC+1
        inc     DST+1
@rest:  cpy     chunk
        beq     @done
        lda     (SRC),y
        sta     (DST),y
        iny
        bne     @rest
@done:  rts

; ---------------------------------------------------------------
; blockno = disk block of the mark of `file`; carry set on error.
; ---------------------------------------------------------------
map:    ldx     file
        lda     mark2,x         ; block index in the file = mark / 512
        lsr     a
        sta     index+1
        lda     mark1,x
        ror     a
        sta     index
        lda     key_lo,x
        sta     blockno
        lda     key_hi,x
        sta     blockno+1
        lda     used,x
        cmp     #2
        bcc     @done           ; seedling: the key block is the data
        beq     @index
        lda     blockno         ; tree: the master index gives the index block
        ldx     blockno+1
        cmp     mst_tag
        bne     @master
        cpx     mst_tag+1
        beq     @have
@master:
        sta     mst_tag
        stx     mst_tag+1
        ldy     #>MASTER
        jsr     read_block
        bcs     @bad
@have:  ldy     index+1
        lda     MASTER,y
        sta     blockno
        lda     MASTER+256,y
        sta     blockno+1
@index: lda     blockno
        ldx     blockno+1
        cmp     idx_tag
        bne     @load
        cpx     idx_tag+1
        beq     @look
@load:  sta     idx_tag
        stx     idx_tag+1
        ldy     #>IDX
        jsr     read_block
        bcs     @bad
@look:  ldy     index
        lda     IDX,y
        sta     blockno
        lda     IDX+256,y
        sta     blockno+1
        ora     blockno
        beq     @sparse         ; not used by the files of this disk
@done:  clc
        rts
@sparse:
@bad:   lda     #0              ; forget the caches: they may be half read
        sta     idx_tag
        sta     idx_tag+1
        sta     mst_tag
        sta     mst_tag+1
        sec
        rts

; Reads block A/X into the page Y (512 bytes).
read_block:
        sta     BLK
        stx     BLK+1
        lda     #0
        sta     BUF
        sty     BUF+1
        lda     #1
        bne     drive
; Command A on `blockno`, buffer already in BUF.
block_io:
        ldx     blockno
        stx     BLK
        ldx     blockno+1
        stx     BLK+1
drive:  sta     CMD
        lda     slotunit
        sta     UNIT
        jmp     (driver)

; ---------------------------------------------------------------
; QUIT: there is no operating system to return to; offer a reboot.
; ---------------------------------------------------------------
do_quit:
        ldx     #$FF
        txs
        lda     $C082
        sta     $C00C           ; 80 columns off
        sta     $C000           ; 80STORE off
        sta     $C051           ; text
        sta     $C054           ; page 1
        jsr     SETKBD
        jsr     SETVID
        jsr     HOME
        lda     slotunit        ; Ctrl-Reset now restarts too
        lsr     a
        lsr     a
        lsr     a
        lsr     a
        ora     #$C0
        sta     boot+2
        sta     SOFTEV+1
        eor     #$A5
        sta     PWREDUP
        lda     #0
        sta     SOFTEV
        lda     #<msg_quit
        ldx     #>msg_quit
        jsr     print
        bit     KBDSTRB
:       bit     KBD
        bpl     :-
        bit     KBDSTRB
boot:   jmp     $C000           ; patched: $Cn00

print:  sta     SRC
        stx     SRC+1
        ldy     #0
:       lda     (SRC),y
        beq     :+
        ora     #$80
        jsr     COUT
        iny
        bne     :-
:       rts

hex:    pha
        lsr     a
        lsr     a
        lsr     a
        lsr     a
        jsr     @digit
        pla
        and     #$0F
@digit: cmp     #10
        bcc     :+
        adc     #6
:       adc     #'0'
        ora     #$80
        jmp     COUT

msg_quit:
        .byte   "MS-DOS CLOSED.", $0D, $0D, "PRESS A KEY TO START AGAIN.", $0D, 0
msg_fail:
        .byte   "MS-DOS: CANNOT LOAD THE BRIDGE, ERROR $", 0

; ---------------------------------------------------------------
; Data (in the file, so that the loaded size is known)
; ---------------------------------------------------------------
driver:     .word 0
slotunit:   .byte 0
command:    .byte 0
save_x:     .byte 0
save_y:     .byte 0
pathlen:    .byte 0
nameofs:    .byte 0
namelen:    .byte 0
entries:    .byte 0
dirblk:     .word 0
rw:         .byte 0
file:       .byte 0
left:       .word 0
done:       .word 0
avail:      .word 0
offset:     .word 0
chunk:      .word 0
index:      .word 0
blockno:    .word 0
idx_tag:    .word 0
mst_tag:    .word 0
used:       .res FILES, 0
key_lo:     .res FILES, 0
key_hi:     .res FILES, 0
eof0:       .res FILES, 0
eof1:       .res FILES, 0
eof2:       .res FILES, 0
mark0:      .res FILES, 0
mark1:      .res FILES, 0
mark2:      .res FILES, 0

        .assert * <= IDX, error, "the second stage does not fit below the buffers"
