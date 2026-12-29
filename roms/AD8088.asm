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
; Floating point is our own code: the results need not match the original PROM bit by bit.
; FF00:019A holds a RETF: FTL (on the ALF disk) pushes a far return address and then 019A
; as the near return of its direct calls. The manual does not mention it.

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
        jae notfp
        jmp near float
notfp:  cmp al, 0f8h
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

; The near return address that FTL gives to the entry points.
        org 19ah
        retf

; ---------------------------------------------------------------------------
; Floating point, commands 21-2F and the direct entry points of page 4-6.
;
; A number is 5 bytes: mantissa (two's complement, point before bit 30) and
; exponent in excess 128. Arguments in registers: TOS = DI (low), BP (high), DL;
; NOS = SI (low), BX (high), CL. The result is left in DI, BP, DL. ES, DS, SS and
; SP are preserved; the other registers are not.
;
; Inside, a number is 8 bytes: magnitude (32 bits, normalized), exponent and sign,
; so that magnitude / 2^32 * 2^exponent is its value.
;   0040 A (accumulator)   0048 B (operand)   0050 W   0058 X   0060 Y
;   0068-006F scratch      0072 term count    0074, 0076 flags  0078 Z      0080 base of x^y

; 21-2F, with DS = 0.
float:  cmp al, 22h
        jb fpush
        je fpop
        mov bl, al
        sub bl, 23h
        xor bh, bh
        shl bx, 1
        mov ax, cs:[bx+ftab]
        mov si, [2bh]
        mov cx, 1000h
        mov ds, cx
        cmp bl, 12h             ; binary: 25-28 and 2C
        je binary
        cmp bl, 4
        jb unary
        cmp bl, 0ch
        jb binary
unary:  push si
        mov di, [si]
        mov bp, [si+2]
        mov dl, [si+4]
        call ax
        pop si
fstore: mov [si], di
        mov [si+2], bp
        mov [si+4], dl
        ret
binary: mov di, [si]
        mov bp, [si+2]
        mov dl, [si+4]
        add si, 5
        push si
        mov bx, [si+2]
        mov cl, [si+4]
        mov si, [si]
        call ax
        pop si
        push ds
        xor ax, ax
        mov ds, ax
        add word [2bh], 5
        pop ds
        jmp fstore
fpush:  sub word [2bh], 5
        ret
fpop:   add word [2bh], 5
        ret
ftab:   dw xfloat, xfix, xadd, xsub, xmul, xdiv, xneg
        dw xlog, xalog, xpow, xsin, xcos, xatn

; --- entry points ----------------------------------------------------------
xfloat: push ds
        call open1
        jmp near close
xneg:   push ds
        call open1
        xor word [46h], 1
        jmp near close
xfix:   push ds
        call open1
        call fixc
        mov di, ax
        mov bp, bx
        mov dl, 9fh
        pop ds
        ret
xadd:   push ds
        call open2
        call fadd
        jmp near close
xsub:   push ds
        call open2
        xor word [4eh], 1
        call fadd
        jmp near close
xmul:   push ds
        call open2
        call fmul
        jmp near close
xdiv:   push ds
        call open2
        call fdiv
        jmp near close
xlog:   push ds
        call open1
        call flog
        jmp near close
xalog:  push ds
        call open1
        call fexp
        jmp near close
xpow:   push ds
        call open2
        call fpow
        jmp near close
xsin:   push ds
        call open1
        mov word [76h], 0
        call ftrig
        jmp near close
xcos:   push ds
        call open1
        mov word [76h], 1
        call ftrig
        jmp near close
xatn:   push ds
        call open1
        call fatn
close:  call pack
        pop ds
        ret

; DS = 0, A = TOS.
open1:  xor ax, ax
        mov ds, ax
        mov ax, di
        mov bx, bp
        mov cl, dl
        mov si, 40h
        jmp near unp
; DS = 0, A = NOS, B = TOS.
open2:  xor ax, ax
        mov ds, ax
        mov ax, si
        mov si, 40h
        call unp
        mov ax, di
        mov bx, bp
        mov cl, dl
        mov si, 48h
; Unpacks mantissa BX:AX and exponent CL into the number at SI.
unp:    mov word [si+6], 0
        test bx, bx
        jns unpos
        mov word [si+6], 1
        not bx
        neg ax
        sbb bx, 0ffffh
unpos:  xor ch, ch
        sub cx, 127
unorm:  test bx, bx
        js unend
        jnz ushift
        test ax, ax
        jnz ushift
        xor cx, cx
        mov word [si+6], 0
        jmp unend
ushift: shl ax, 1
        rcl bx, 1
        dec cx
        jmp unorm
unend:  mov [si], ax
        mov [si+2], bx
        mov [si+4], cx
        ret

; Packs A into DI, BP, DL, rounding; overflow saturates and underflow gives zero.
pack:   mov ax, [40h]
        mov bx, [42h]
        mov cx, [44h]
        test bx, bx
        jns pzero
        add ax, 1
        adc bx, 0
        jnc pround
        mov bx, 8000h
        inc cx
pround: shr bx, 1
        rcr ax, 1
        cmp word [46h], 0
        je prange
        not bx
        neg ax
        sbb bx, 0ffffh
        cmp bx, 0c000h          ; -0.5 is written -1.0 * 2^-1
        jne prange
        test ax, ax
        jnz prange
        shl bx, 1
        dec cx
prange: cmp cx, 127
        jg pover
        cmp cx, -128
        jl pzero
        mov di, ax
        mov bp, bx
        mov dl, cl
        add dl, 80h
        ret
pzero:  xor di, di
        xor bp, bp
        xor dl, dl
        ret
pover:  mov dl, 0ffh
        cmp word [46h], 0
        jne pnover
        mov di, 0ffffh
        mov bp, 7fffh
        ret
pnover: xor di, di
        mov bp, 8000h
        ret

; A = the number at SI, DI = destination.
copy:   mov ax, [si]
        mov [di], ax
        mov ax, [si+2]
        mov [di+2], ax
        mov ax, [si+4]
        mov [di+4], ax
        mov ax, [si+6]
        mov [di+6], ax
        ret
; A or B = the constant at CS:SI.
lca:    mov ax, cs:[si]
        mov [40h], ax
        mov ax, cs:[si+2]
        mov [42h], ax
        mov ax, cs:[si+4]
        mov [44h], ax
        mov ax, cs:[si+6]
        mov [46h], ax
        ret
lcb:    mov ax, cs:[si]
        mov [48h], ax
        mov ax, cs:[si+2]
        mov [4ah], ax
        mov ax, cs:[si+4]
        mov [4ch], ax
        mov ax, cs:[si+6]
        mov [4eh], ax
        ret
addc:   call lcb
        jmp near fadd
mulc:   call lcb
        jmp near fmul
ab:     mov si, 40h
        mov di, 48h
        jmp copy
ax2:    mov si, 40h
        mov di, 58h
        jmp copy
xa:     mov si, 58h
        mov di, 40h
        jmp copy
xb:     mov si, 58h
        mov di, 48h
        jmp copy

; W = A * A
square: call ab
        call fmul
        mov si, 40h
        mov di, 50h
        jmp near copy

; A = polynomial in W; CX coefficients at CS:SI, highest degree first.
horner: mov [72h], cx
        call lca
hloop:  add si, 8
        dec word [72h]
        jz hdone
        push si
        mov si, 50h
        mov di, 48h
        call copy
        call fmul
        pop si
        push si
        call addc
        pop si
        jmp hloop
hdone:  ret

azero:  xor ax, ax
        mov [40h], ax
        mov [42h], ax
        mov [44h], ax
        mov [46h], ax
        ret
; A = the largest number with the sign already in A.
amax:   mov word [40h], 0ffffh
        mov word [42h], 0ffffh
        mov word [44h], 1000
        ret

; A = A + B
fadd:   cmp word [4ah], 0
        jne fb0
        ret
fb0:    cmp word [42h], 0
        jne fa0
        mov si, 48h
        mov di, 40h
        jmp near copy
fa0:    mov cx, [44h]
        cmp cx, [4ch]
        jge fa1
        mov si, 40h             ; swap, so that A has the larger exponent
        mov di, 68h
        call copy
        mov si, 48h
        mov di, 40h
        call copy
        mov si, 68h
        mov di, 48h
        call copy
        mov cx, [44h]
fa1:    mov si, cx
        sub si, [4ch]
        cmp si, 34
        jge fdone
        mov ax, [48h]
        mov bx, [4ah]
        xor dx, dx              ; guard bits
fa2:    test si, si
        jz fa3
        shr bx, 1
        rcr ax, 1
        rcr dx, 1
        dec si
        jmp fa2
fa3:    mov di, [46h]
        cmp di, [4eh]
        jne fa5
        add ax, [40h]
        adc bx, [42h]
        jnc fa4
        rcr bx, 1
        rcr ax, 1
        rcr dx, 1
        inc cx
fa4:    mov [68h], dx
        jmp near norm
fa5:    mov si, [40h]
        mov di, [42h]
        neg dx
        sbb si, ax
        sbb di, bx
        mov ax, si
        mov bx, di
        jnc fa4
        not dx
        not ax
        not bx
        add dx, 1
        adc ax, 0
        adc bx, 0
        mov di, [4eh]
        mov [46h], di
        jmp fa4
fdone:  ret

; A = normalized and rounded BX:AX (guard bits at 0068), exponent CX, sign of A.
norm:   mov dx, [68h]
        mov si, bx
        or si, ax
        or si, dx
        jnz nloop
        jmp near azero
nloop:  test bx, bx
        js nround
        shl dx, 1
        rcl ax, 1
        rcl bx, 1
        dec cx
        jmp nloop
nround: shl dx, 1
        jnc nstore
        add ax, 1
        adc bx, 0
        jnc nstore
        mov bx, 8000h
        inc cx
nstore: mov [40h], ax
        mov [42h], bx
        mov [44h], cx
        ret

; A = A * B
fmul:   cmp word [42h], 0
        jne near2
        jmp near azero
near2:  cmp word [4ah], 0
        jne near3
        jmp near azero
near3:  mov ax, [46h]
        xor ax, [4eh]
        mov [46h], ax
        mov cx, [44h]
        add cx, [4ch]
        mov ax, [40h]
        mul word [48h]
        mov bx, dx
        xor si, si
        xor di, di
        mov ax, [40h]
        mul word [4ah]
        add bx, ax
        adc si, dx
        adc di, 0
        mov ax, [42h]
        mul word [48h]
        add bx, ax
        adc si, dx
        adc di, 0
        mov ax, [42h]
        mul word [4ah]
        add si, ax
        adc di, dx
        js fm1
        shl bx, 1
        rcl si, 1
        rcl di, 1
        dec cx
fm1:    mov [68h], bx
        mov ax, si
        mov bx, di
        jmp near norm

; A = A / B
fdiv:   cmp word [4ah], 0
        jne near4
        jmp near amax
near4:  cmp word [42h], 0
        jne near5
        jmp near azero
near5:  mov ax, [46h]
        xor ax, [4eh]
        mov [46h], ax
        mov cx, [44h]
        sub cx, [4ch]
        mov si, [40h]
        mov di, [42h]
        mov word [68h], 0       ; bit 32 of the remainder
        mov ax, si
        mov bx, di
        sub ax, [48h]
        sbb bx, [4ah]
        jnc fd1
        shl si, 1
        rcl di, 1
        rcl word [68h], 1
        jmp fd2
fd1:    inc cx
fd2:    mov word [6ah], 32
fd3:    mov ax, si
        mov bx, di
        mov dx, [68h]
        sub ax, [48h]
        sbb bx, [4ah]
        sbb dx, 0
        jc fd4
        mov si, ax
        mov di, bx
        mov [68h], dx
        stc
        jmp fd5
fd4:    clc
fd5:    rcl word [6ch], 1
        rcl word [6eh], 1
        shl si, 1
        rcl di, 1
        rcl word [68h], 1
        dec word [6ah]
        jnz fd3
        mov ax, si
        mov bx, di
        mov dx, [68h]
        sub ax, [48h]
        sbb bx, [4ah]
        sbb dx, 0
        mov dx, 0
        jc fd6
        mov dx, 8000h
fd6:    mov [68h], dx
        mov ax, [6ch]
        mov bx, [6eh]
        jmp near norm

; BX:AX = greatest integer not above A, saturated to 32 bits.
fixc:   mov ax, [40h]
        mov bx, [42h]
        xor dx, dx              ; non-zero if a fraction was lost
        mov si, 32
        sub si, [44h]
        jl fxsat
        cmp si, 33
        jle fx1
        mov si, 33
fx1:    test si, si
        jz fx2
        shr bx, 1
        rcr ax, 1
        adc dx, 0
        dec si
        jmp fx1
fx2:    cmp word [46h], 0
        jne fxneg
        test bx, bx
        js fxsat
        ret
fxneg:  test dx, dx
        jz fx3
        add ax, 1
        adc bx, 0
        jc fxsat
fx3:    cmp bx, 8000h
        ja fxsat
        jne fx4
        test ax, ax
        jnz fxsat
fx4:    not bx
        neg ax
        sbb bx, 0ffffh
        ret
fxsat:  cmp word [46h], 0
        jne fxsn
        mov ax, 0ffffh
        mov bx, 7fffh
        ret
fxsn:   xor ax, ax
        mov bx, 8000h
        ret

; A = the signed integer in AX (itof) or BX:AX (ltof).
itof:   xor bx, bx
        test ax, ax
        jns ltof
        dec bx
ltof:   mov word [46h], 0
        test bx, bx
        jns lt1
        mov word [46h], 1
        not bx
        neg ax
        sbb bx, 0ffffh
lt1:    mov cx, 32
        mov word [68h], 0
        jmp near norm

; A = log2 A. Zero and negative arguments give the most negative number.
flog:   cmp word [46h], 0
        jne flbad
        cmp word [42h], 0
        je flbad
        mov ax, [44h]
        dec ax
        mov [74h], ax           ; k, with 1 <= f < 2
        mov word [44h], 1
        cmp word [42h], 0b504h  ; above the square root of 2: halve
        jbe fl1
        mov word [44h], 0
        inc word [74h]
fl1:    call ax2                ; X = f
        mov si, cone
        call addc
        mov si, 40h
        mov di, 60h
        call copy               ; Y = f + 1
        call xa
        mov si, cmone
        call addc
        mov si, 60h
        mov di, 48h
        call copy
        call fdiv               ; z = (f - 1) / (f + 1)
        call ax2
        call square
        mov si, tlog
        mov cx, 7
        call horner
        call xb
        call fmul
        mov si, c2ln2
        call mulc
        call ax2
        mov ax, [74h]
        call itof
        call xb
        jmp near fadd
flbad:  mov word [46h], 1
        jmp near amax

; A = 2^A
fexp:   cmp word [42h], 0
        je feone
        cmp word [44h], 8
        jg febig
        call ax2                ; X = y
        mov si, chalf
        call addc
        call fixc
        mov [74h], ax           ; n
        neg ax
        call itof
        call xb
        call fadd               ; r = y - n
        mov si, cln2
        call mulc
        mov si, 40h
        mov di, 50h
        call copy
        mov si, texp
        mov cx, 11
        call horner
        mov ax, [44h]
        add ax, [74h]
        mov [44h], ax
        ret
feone:  mov si, cone
        jmp near lca
febig:  cmp word [46h], 0
        je near6
        jmp near azero
near6:  jmp near amax

; A = A^B. A negative base needs an integer exponent (otherwise the result is 0).
fpow:   cmp word [4ah], 0
        je feone
        cmp word [42h], 0
        jne fp1
        cmp word [4eh], 0
        jne near7
        jmp near azero
near7:  mov word [46h], 0
        jmp near amax
fp1:    mov word [76h], 0       ; sign of the result
        mov si, 48h
        mov di, 78h
        call copy               ; Z = exponent
        cmp word [46h], 0
        je fp4
        mov cx, [4ch]
        cmp cx, 0
        jg near8
        jmp near azero
near8:  cmp cx, 32
        jg fp3
        mov ax, [48h]
        mov bx, [4ah]
        xor dx, dx
fp2:    shl ax, 1
        rcl bx, 1
        rcl dx, 1
        dec cx
        jnz fp2
        or ax, bx
        jz near9
        jmp near azero
near9:  and dx, 1
        mov [76h], dx
fp3:    mov word [46h], 0
fp4:    mov ax, [76h]
        push ax
        mov si, 40h
        mov di, 80h
        call copy               ; x, for the square root
        call flog
        mov si, 78h
        mov di, 48h
        call copy
        call fmul
        call fexp
        call froot
        pop ax
        mov [46h], ax
        ret

; A = sin A ([0076] = 0) or cos A ([0076] = 1).
ftrig:  cmp word [44h], 30      ; beyond 2^30 no digit of the angle is left
        jle near10
        jmp near azero
near10: mov si, 40h
        mov di, 78h
        call copy               ; Z = x
        mov si, c2pi
        call mulc
        mov si, chalf
        call addc
        call fixc
        mov [74h], ax           ; q = nearest multiple of pi/2
        call ltof
        mov si, 40h
        mov di, 60h
        call copy               ; Y = q
        mov si, cp1             ; r = (x - q * P1) - q * P2
        call mulc
        xor word [46h], 1
        mov si, 78h
        mov di, 48h
        call copy
        call fadd
        mov si, 40h
        mov di, 78h
        call copy
        mov si, 60h
        mov di, 40h
        call copy
        mov si, cp2
        call mulc
        xor word [46h], 1
        mov si, 78h
        mov di, 48h
        call copy
        call fadd
        call ax2                ; X = r
        call square
        mov ax, [76h]
        add ax, [74h]
        mov [76h], ax
        test word [76h], 1
        jnz ftcos
        mov si, tsin
        mov cx, 7
        call horner
        call xb
        call fmul
        jmp ftsign
ftcos:  mov si, tcos
        mov cx, 7
        call horner
ftsign: test word [76h], 2
        jz ftend
        xor word [46h], 1
ftend:  ret

; A = arctan A
fatn:   cmp word [42h], 0
        je ftend
        mov ax, [46h]
        mov [76h], ax
        mov word [46h], 0
        mov word [74h], 0       ; 1: took 1/x, 2: add pi/6
        cmp word [44h], 0
        jle at1
        mov word [74h], 1
        call ab
        mov si, cone
        call lca
        call fdiv
at1:    cmp word [44h], -1      ; above tan(pi/12)?
        jl at3
        jg at2
        cmp word [42h], 8930h
        jbe at3
at2:    call ax2                ; z = (x * sqrt3 - 1) / (x + sqrt3)
        mov si, csqrt3
        call addc
        mov si, 40h
        mov di, 60h
        call copy
        call xa
        mov si, csqrt3
        call mulc
        mov si, cmone
        call addc
        mov si, 60h
        mov di, 48h
        call copy
        call fdiv
        add word [74h], 2
at3:    call ax2
        call square
        mov si, tatn
        mov cx, 9
        call horner
        call xb
        call fmul
        test word [74h], 2
        jz at4
        mov si, cpi6
        call addc
at4:    test word [74h], 1
        jz at5
        xor word [46h], 1
        mov si, cpi2
        call addc
at5:    mov ax, [76h]
        mov [46h], ax
        ret

; Constants: mantissa (32 bits, 0.5 <= m < 1), binary exponent, sign.
cone:   dw 0, 8000h, 1, 0
cmone:  dw 0, 8000h, 1, 1
chalf:  dw 0, 8000h, 0, 0
csqrt3: dw 0d743h, 0ddb3h, 1, 0
cpi6:   dw 91c1h, 860ah, 0, 0
cpi2:   dw 0daa2h, 0c90fh, 1, 0
c2pi:   dw 836eh, 0a2f9h, 0, 0
cp1:    dw 0, 0c90fh, 1, 0
cp2:    dw 2169h, 0daa2h, 0fff1h, 0
cln2:   dw 17f8h, 0b172h, 0, 0
c2ln2:  dw 3b29h, 0b8aah, 2, 0
tlog:   dw 0d89eh, 9d89h, 0fffdh, 0
        dw 8ba3h, 0ba2eh, 0fffdh, 0
        dw 38e4h, 0e38eh, 0fffdh, 0
        dw 2492h, 9249h, 0fffeh, 0
        dw 0cccdh, 0cccch, 0fffeh, 0
        dw 0aaabh, 0aaaah, 0ffffh, 0
        dw 0, 8000h, 1, 0
texp:   dw 7dbch, 93f2h, 0ffebh, 0
        dw 1d2bh, 0b8efh, 0ffeeh, 0
        dw 0d0h, 0d00dh, 0fff1h, 0
        dw 0d0h, 0d00dh, 0fff4h, 0
        dw 60b6h, 0b60bh, 0fff7h, 0
        dw 8889h, 8888h, 0fffah, 0
        dw 0aaabh, 0aaaah, 0fffch, 0
        dw 0aaabh, 0aaaah, 0fffeh, 0
        dw 0, 8000h, 0, 0
        dw 0, 8000h, 1, 0
        dw 0, 8000h, 1, 0
tsin:   dw 309dh, 0b092h, 0ffe0h, 0
        dw 2b40h, 0d732h, 0ffe7h, 1
        dw 1d2bh, 0b8efh, 0ffeeh, 0
        dw 0d0h, 0d00dh, 0fff4h, 1
        dw 8889h, 8888h, 0fffah, 0
        dw 0aaabh, 0aaaah, 0fffeh, 1
        dw 0, 8000h, 1, 0
tcos:   dw 0c780h, 8f76h, 0ffe4h, 0
        dw 7dbch, 93f2h, 0ffebh, 1
        dw 0d0h, 0d00dh, 0fff1h, 0
        dw 60b6h, 0b60bh, 0fff7h, 1
        dw 0aaabh, 0aaaah, 0fffch, 0
        dw 0, 8000h, 0, 1
        dw 0, 8000h, 1, 0
tatn:   dw 0f0f1h, 0f0f0h, 0fffch, 0
        dw 8889h, 8888h, 0fffdh, 1
        dw 0d89eh, 9d89h, 0fffdh, 0
        dw 8ba3h, 0ba2eh, 0fffdh, 1
        dw 38e4h, 0e38eh, 0fffdh, 0
        dw 2492h, 9249h, 0fffeh, 1
        dw 0cccdh, 0cccch, 0fffeh, 0
        dw 0aaabh, 0aaaah, 0ffffh, 1
        dw 0, 8000h, 1, 0

; Direct entry points, at the addresses of page 4-6.
        org 0b97h
        jmp near xfix
        org 0bb1h
        jmp near xsub
        org 0bb4h
        jmp near xadd
        org 0bfah
        jmp near xfloat
        org 0c25h
        jmp near xneg
        org 0c36h
        jmp near xmul
        org 0c7fh
        jmp near xdiv
; For x^0.5 one Newton step, r = (r + x / r) / 2, so that the root of a perfect square is
; exact: BENCHMARK, on the ALF disk, loops up to SQR(n) under FTL.
froot:  cmp word [78h], 0       ; is Z = 0.5?
        jne fr0
        cmp word [7ah], 8000h
        jne fr0
        cmp word [7ch], 0
        jne fr0
        cmp word [7eh], 0
        jne fr0
        mov si, 40h
        mov di, 60h
        call copy               ; r
        mov si, 80h
        mov di, 40h
        call copy
        mov si, 60h
        mov di, 48h
        call copy
        call fdiv
        mov si, 60h
        mov di, 48h
        call copy
        call fadd
        dec word [44h]
fr0:    ret
        org 0d3bh
        jmp near xlog
        org 0d82h
        jmp near xpow
        org 0d94h
        jmp near xalog
        org 0df1h
        jmp near xcos
        org 0dfch
        jmp near xsin
        org 0e4eh
        jmp near xatn

        org 0fech
        db "OPEN"               ; identification shown by CPM86

        org 0ff0h               ; reset vector (FFFF0)
        jmp 0ff00h:start

        org 0fffh
        db 0
