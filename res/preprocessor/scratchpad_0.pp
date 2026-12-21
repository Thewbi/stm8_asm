// res\C\samples\c_samples\float_4.c

int main() {

    float a = 3.14159f;
    float b = 3.14159f;

    float c = 0.0f;

    c = a - b;

    __asm {
        ;movss xmm0, real4 ptr [rbp-4]
        call print_float32
    }

    return 1;
}

__asm {

    ; SOURCE:
;   https://stackoverflow.com/questions/61367442/how-to-print-floating-point-numbers-in-assembly-without-c-library
; DESCRIPTION:
;   Print the float stored in xmm0.
;   This function cannot print double precision double!
;   To print a double precision double, use print_float64
; ARGUMENTS / INPUT:
;   put single precision float to print into xmm0
; OUTPUT:
;   The function immediately prints the value in xmm0 as a side-effect and does not
;   return any value.
; IMPLEMENTATION:
;   Why are there 2 while loops? (while1 and while2)
;   The logic for this code is it first prints the fraction of the number before the
;   precision point by integer conversion (= while1). The it will print 5 digits after
;   precision point by multiplying by 100000 and again convert into integer and print (= while2).
;   It maybe works for larger numbers if I convert 64 bit float to 64 bit int (rax)
;   but I did not find the instruction to do this.
print_float32 PROC

    ; prelude - create stack frame
    push rbp ; save base of current stack frame to restore it later
    mov rbp, rsp ; set new base of new stack frame (to current stack pointer)

    ;dec rsp

    ; r8 ??? maybe the number of characters that have been pushed onto the stack
    mov r8,       0

    ; r9 is 1 if the float is negative, initalize with zero
    mov r9,       0

    pxor xmm1,       xmm1            ; clear xmm1, set to zero
    ucomisd xmm0,       xmm1            ; compare xmm0 (parameter) to xmm1 (zero)
    jnbe positive                                ; if xmm0 is positive, skip to label

negative:
    mov r9,       1               ; remember negative

    ; invert value in xmm0
    sub rsp, 4                                              ; make space for a dword
    mov dword ptr [rsp] ,       -1
    cvtsi2ss xmm1,       dword ptr [rsp] ; convert int to float
    mulsd xmm0,       xmm1            ; invert xmm0, make it positive
    add rsp, 4                                              ; remove space for a qword

positive:
    xor rax,       rax             ; clear rax

    ; convert double to int with truncation (instead of rounding)
    ;cvttsd2si eax             ,       xmm0
    cvttss2si eax             ,       xmm0

    mov rdi,       10              ; load value 10 into rdi

    ; a dot goes to the very bottom of the print stack so it is printed last
    ; then the digits are pushed in reverse order so they are printed in correct order
    ; lastly, a minus sign is pushed if the number is negative so that it is printed first

    ; [STACK_PRINT] push character onto the stack
    dec rsp
    mov byte ptr [rsp], '.'

; loop
while1:

    ; clear rdx to zero because it will store the result of the division
    xor rdx,       rdx

    ; https://treeniks.github.io/x86-64-simplified/instructions/binary-arithmetic-instructions/div.html
    ; Unsigned divide RDX:RAX by r/m64
    ; INPUT:
    ; This instruction implicitly divides the value in RDX:RAX by the argument (rdi)
    ; rdi still contains the value 10
    ; OUTPUT:
    ; RAX = Quotient, RDX = Remainder
    div rdi

    ; convert digit to ASCII character for printing
    add rdx,       48

    ; [STACK_PRINT] push character onto the stack
    dec rsp
    mov [rsp], dl

    ; check if rax is consumed
    cmp rax, 0

    ; if there are still digits to print inside rax, continue the loop
    jnbe while1

    ; if the xmm0 is negative, put a '-' character into the string buffer
    ; otherwise directly continue to print
    cmp r9,       1
    jne print

    ; [STACK_PRINT] push character onto the stack
    ;dec rsi
    ;mov byte ptr [rsi]  ,      '-'
    dec rsp
    mov byte ptr[rsp], '-'
print:

    ; [STACK_PRINT]
    cmp rbp, rsp ; pop characters off the stack until rsp matches rbp again
    je second_part

print_integral_part:

    ; backup rax and xmm0 because the call to putchar will override rax and xmm0
    mov r15, rax
    ;mov r14, rsi
    movaps xmm15, xmm0
    ; print char
    xor rcx, rcx
    mov cl, byte ptr[rsp]
    call putchar
    ; restore rax
    mov rax, r15
    ;mov rsi, r14
    movaps xmm0, xmm15

    inc rsp

    cmp rbp, rsp
    jne print_integral_part

; End of output of value left of decimal point
;------------------------------------------------------------------------------------------
; Start of output of value right of decimal point

second_part:
    ; remove the non-fractional part of the float number by
    ; converting the number to an integer using trunction
    ; and then subtracting the integer part from the entire number
    ; to only have the fractional part left
    xor rax             ,       rax
    ;cvttsd2si eax             ,       xmm0
    cvttss2si eax             ,       xmm0
    ;cvtsi2sd xmm1            ,       eax
    cvtsi2ss xmm1            ,       eax
    subss xmm0            ,       xmm1

    ; xmm0 now contains the fractional part without the integer part

    ; multiply the fractional part by 100000 which shifts it to the left until
    ; five digits are shown as integer part
    ; example: 0.123456789 -> 12345.6789 (= 1.23456789e+4)
    mov rax             ,       100000

    ; perform the multiplication between the value in rax and the value in xmm0
    ; rax goes into xmm1, xmm0 and xmm1 are multiplied, result goes into xmm0
    ;cvtsi2sd xmm1            ,       eax
    cvtsi2ss xmm1            ,       eax
    mulss xmm0            ,       xmm1
    xor rax             ,       rax

    ; convert xmm0 into eax with rounding
    ;cvtsd2si eax             ,       xmm0
    cvtss2si eax             ,       xmm0

    mov rdi             ,       10

    ; setup a copy of the stack pointer
    mov rsi             ,       rsp
    ;lea             rsi             ,       [rsp-8]
while2:

    ; exact same code as in while1 to print an integer to screen!
    xor rdx             ,       rdx
    div rdi

    ; convert digit to ASCII char
    add rdx             ,       48

    ; [STACK_PRINT]
    dec rsp
    mov [rsp], dl

    ; check if rax is completely printed
    cmp rax, 0

    jnbe while2

    ; [STACK_PRINT]
    cmp rbp, rsp ; pop characters off the stack until rsp matches rbp again
    je end_part

print_fractional_part:

    ; backup rax and xmm0 because the call to putchar will override rax and xmm0
    mov r15, rax
    ;mov r14, rsi
    movaps xmm15, xmm0
    ; print char
    xor rcx, rcx
    mov cl, byte ptr[rsp]
    call putchar
    ; restore rax
    mov rax, r15
    ;mov rsi, r14
    movaps xmm0, xmm15

    inc rsp

    cmp rbp, rsp
    jne print_fractional_part

end_part:

    ; epilog - restore stack pointer
    mov rsp, rbp
    pop rbp

    ret

print_float32 ENDP

}