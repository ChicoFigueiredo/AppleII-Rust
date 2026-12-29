; Open firmware for the ALF AD8088 card. NOT the original ALF ROM: no copy of it is known.
; Protocol: docs/cartas/ad8088.md. 4 KB, mirrored over C0000-FFFFF.
; Rebuild: AD8088_ROM_WRITE=1 cargo test -p apple2-roms --test ad8088_rom
;
; Ports: in 1 bit 0 = command pending, in 2 = command, in 3/4 = card registers $E/$F,
;        out 0 = tell the Apple we are done.

        org 0
start:  cli
        cld
idle:   mov ax, 1000h           ; the Apple II main memory
        mov ds, ax
        in al, 1
        test al, 1
        jz idle
        in al, 2
        cmp al, 0feh
        je param
        cmp al, 0ffh
        jne idle
param:  mov ah, al
        in al, 3
        mov bl, al
        in al, 4
        mov bh, al              ; bx = parameter block
        cmp ah, 0ffh
        je go
        les di, [bx]            ; command FE: copy
        mov cx, [bx+8]
        lds si, [bx+4]
        rep movsb
        out 0, al
        jmp idle
go:     jmp far [bx]            ; command FF: start at the far address

        org 0fech
        db "OPEN"               ; identification shown by CPM86

        org 0ff0h               ; reset vector (FFFF0)
        jmp 0ff00h:start

        org 0fffh
        db 0
