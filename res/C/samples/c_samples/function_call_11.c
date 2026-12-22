// res\C\samples\c_samples\function_call_11.c

//// https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/fabs-fabsf-fabsl?view=msvc-170
//float fabs(
//   float x
//);

//// https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/fabs-fabsf-fabsl?view=msvc-170
//float fabsf(
//   float x
//);

// // https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/sin-sinf-sinl?view=msvc-170
// sinf(float x), cosf(float x), tanf(float x), asinf(float x), acosf(float x), atanf(float x)
// sinhf(float x), coshf(float x), tanhf(float x), asinhf(float x), acoshf(float x), atanhf(float x)
// expf(float x), exp2f(float x), logf(float x), log10f(float x), log2f(float x)
// sqrtf(float x), cbrtf(float x)
// fabsf(float x), ceilf(float x), floorf(float x), roundf(float x), truncf(float x)
// erff(float x), erfcf(float x), tgammaf(float x), lgammaf(float x)

float sinf(
    float x
);

//int float_func(float a) {
//    return 1;
//}



// Let AI create a sinf() table:
// create table of return values of sinf() called in 0.1f increments between 0.0f and 10.0f
//
// Lookup Table (0.0f to 10.0f)
//
// Input (x)	sinf(x)
// 0.0f	        0.0000000f
// 0.1f	        0.0998334f
// 0.2f	        0.1986693f
// 0.3f	        0.2955202f
// 0.4f	        0.3894183f
// 0.5f	        0.4794255f
// 0.6f	        0.5646425f
// 0.7f	        0.6442177f
// 0.8f	        0.7173561f
// 0.9f	        0.7833269f
// 1.0f	        0.8414710f
// 1.1f	        0.8912074f
// 1.2f	        0.9320391f
// 1.3f	        0.9635582f
// 1.4f	        0.9854497f
// 1.5f	        0.9974950f
// 1.6f	        0.9995736f
// 1.7f	        0.9916648f
// 1.8f	        0.9738476f
// 1.9f	        0.9463001f
// 2.0f	        0.9092974f
// 2.1f	        0.8632093f
// 2.2f	        0.8084964f
// 2.3f	        0.7457052f
// 2.4f	        0.6754631f
// 2.5f	        0.5984721f
// 2.6f	        0.5155013f
// 2.7f	        0.4273798f
// 2.8f	        0.3349882f
// 2.9f	        0.2392492f
// 3.0f	        0.1411200f
// 3.1f	        0.0415805f
// 3.2f	        -0.0583742f
// 3.3f	        -0.1577456f
// 3.4f	        -0.2555412f
// 3.5f	        -0.3507832f
// 3.6f	        -0.4425206f
// 3.7f	        -0.5298362f
// 3.8f	        -0.6118578f
// 3.9f	        -0.6877663f
// 4.0f	        -0.7568025f
// 4.1f	        -0.8182771f
// 4.2f	        -0.8715759f
// 4.3f	        -0.9161660f
// 4.4f	        -0.9516021f
// 4.5f	        -0.9775301f
// 4.6f	        -0.9936910f
// 4.7f	        -0.9999233f
// 4.8f	        -0.9961646f
// 4.9f	        -0.9824526f
// 5.0f	        -0.9589243f
// 5.1f	        -0.9258147f
// 5.2f	        -0.8834545f
// 5.3f	        -0.8322673f
// 5.4f	        -0.7727644f
// 5.5f	        -0.7055403f
// 5.6f	        -0.6312667f
// 5.7f	        -0.5506853f
// 5.8f	        -0.4646020f
// 5.9f	        -0.3738766f
// 6.0f	        -0.2794155f
// 6.1f	        -0.1821626f
// 6.2f	        -0.0830891f
// 6.3f	        0.0168141f


int main() {

    //int result;
    float result;
    //float input = 0.0f;
    //float input = 4.5f;

    //result = float_func(input);

    //int i = 0;
    //for (i = 0; i < 10; i++) {
    //
    //    result = sinf(input);
    //
    //    __asm {
    //        call print_float32
    //    }
    //
    //    input = input + 0.1f;
    //
    //}

    //result = fabs(input);

    float input = 2.6f;
    result = sinf(input);

    __asm {
        call print_float32
    }

    return 0;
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