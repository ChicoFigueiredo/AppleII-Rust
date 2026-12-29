; Open firmware for the ALF AD8088 card, written from the description in the card's manual
; (chapter 4, "PROM routines"). NOT the original ALF PROM: no copy of it is known.
; 4 KB at FF000-FFFFF. Rebuild: AD8088_ROM_WRITE=1 cargo test -p apple2-roms --test ad8088_rom
;
; I/O: in 0 = byte from the Apple, in 1 = status (bit 7 = 0: byte waiting, bits 0-3: port),
;      out 0 = ready for the next byte.
;
; On-board RAM, segment 0 (the manual reserves 0-1FF for the PROM):
;   0000 divide overflow vector      0009 random number (4 bytes)   000D sequence pointer
;   0014 first unused command code   0015 user command table (dword)
;   001E-002C parameters of ports 1-15 (address A = 0029, address B = 002B)
;   stack from 07FF down
;
; Floating-point commands 21-2F are not implemented.

        org 0
start:  cli
        cld
        xor ax, ax
        mov ss, ax
        mov sp, 800h
        mov ds, ax
        mov byte [14h], 30h
        mov word [9], 1
        mov word [0bh], 0

idle:   cld
        xor ax, ax
        mov ds, ax
        call shuffle
        in al, 1
        test al, 80h
        jnz idle
        and al, 0fh
        jz command
        mov bl, al              ; ports 1-15 only store a parameter
        xor bh, bh
        in al, 0
        mov [bx+1dh], al
        out 0, al
        jmp idle
command: in al, 0
        call run
        out 0, al
        jmp idle

; Runs the command in AL with DS = 0.
run:    cmp al, 1dh
        jb done                 ; 00 reset, 01-1C graphics subsystem
        cmp al, 21h
        jb math
        cmp al, 30h
        jb done                 ; floating point
        cmp al, 0f8h
        jb user
        cmp al, 0fbh
        jb done                 ; reserved
        jne misc
        jmp near sequence
misc:   cmp al, 0fch
        je random
        mov bx, [2bh]
        mov cx, 1000h
        mov ds, cx              ; parameter table in the Apple memory
        cmp al, 0fdh
        je setmem
        cmp al, 0feh
        je move
        call far [bx]           ; FF CALL
done:   ret

setmem: les di, [bx]
        mov cx, [bx+4]
        mov al, [bx+6]
        rep stosb
        ret

move:   les di, [bx]
        mov cx, [bx+8]
        lds si, [bx+4]
        rep movsb
        ret

random: mov al, [9]
        mov bx, [2bh]
        mov cx, 1000h
        mov ds, cx
        mov [bx], al
        ret

; 30-F7: user routines, called far with AL = command code.
user:   cmp al, [14h]
        jae none
        mov bl, al
        sub bl, 30h
        xor bh, bh
        shl bx, 1
        shl bx, 1
        lds si, [15h]
        call far [bx+si]
none:   ret

; 1D-20: 16-bit multiply and divide on the operands at address B.
math:   mov word [0], divtrap
        mov word [2], 0ff00h
        mov bx, [2bh]
        mov cx, 1000h
        mov ds, cx
        mov cl, al
        mov ax, [bx]
        mov dx, [bx+2]
        cmp cl, 1eh
        jb umul
        je smul
        cmp cl, 1fh
        je udiv
        idiv word [bx+4]
        jmp store
umul:   mul word [bx+2]
        jmp store
smul:   imul word [bx+2]
        jmp store
udiv:   div word [bx+4]
store:  mov [bx], ax
        mov [bx+2], dx
        ret
; The 8088 pushes the address after the division: report 8000 and resume.
divtrap: mov ax, 8000h
        iret

; FB SEQUENCE: (port, byte) pairs at address B, ended by (0, 0).
sequence: mov ax, [2bh]
        mov [0dh], ax
next:   xor ax, ax
        mov ds, ax
        mov si, [0dh]
        add word [0dh], 2
        mov ax, 1000h
        mov ds, ax
        mov ax, [si]
        xor bx, bx
        mov ds, bx
        and al, 0fh
        jz seqcmd
        mov bl, al
        mov [bx+1dh], ah
        jmp next
seqcmd: mov al, ah
        cmp al, 0
        je ended
        cmp al, 0fbh
        je sequence
        call run
        jmp next
ended:  ret

; new = (old * 2 + (bit 2 xor bit 30)) mod 2^31
shuffle: mov al, [9]
        shr al, 1
        shr al, 1
        mov ah, [0ch]
        mov cl, 6
        shr ah, cl
        xor al, ah
        shr al, 1
        rcl word [9], 1
        rcl word [0bh], 1
        and byte [0ch], 7fh
        ret

        org 0fech
        db "OPEN"               ; identification shown by CPM86

        org 0ff0h               ; reset vector (FFFF0)
        jmp 0ff00h:start

        org 0fffh
        db 0
