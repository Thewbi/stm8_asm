# Links

* [0] https://exercism.org/de/tracks/x86-64-assembly/concepts/floating-point-numbers
* [1] https://github.com/NDXDeveloper/reverse-engineering-gcc-gpp-training/blob/main/03-x86-64-assembly/09-introduction-simd.md

## Which Extension is Used

Floating point numbers on x86 can be implemented in several ways

- FPU (Floating Point Unit) / Coprocessor
- SSE2, SSE3, SSE4
- AVX2 (Advanced Vector Extensions 2)

Out of these possibilities, Nora Sandler uses SSE2.

from [1]:
"In x86-64 mode, SSE2 is guaranteed — it is part of the baseline AMD64 specification. This means any x86-64 binary can use the xmm0–xmm15 registers and SSE2 instructions without a prior check. That is why GCC uses SSE2 as the default baseline, even without a specific flag."

SSE2 adds xmm registers.
This document also describes SSE2!

## Debugging (Showing the XMM registers in MSVC)

Open the Register-window: Debug > Windows > Registers
Inside the Registers-window, open the context menu by right-clicking and select SSE from the list.
This will show all xmm registers inside the Registers-window.

## General

-1.23 oder 3.1415

IEEE-754-Standard.

Eine Gleitkommazahl mit einfacher Genauigkeit ist 32 Bit breit, eine mit doppelter Genauigkeit 64 Bit.

XMM-Register
In x86-64 gibt es 16 dedizierte Register für Gleitkommaarithmetik, benannt xmm0 bis xmm15.

Diese Register sind mindestens 128 Bit breit, aber neuere Prozessoren erhöhen dies auf 256 Bit oder 512 Bit. In der Praxis nutzen die meisten Gleitkommazahlen jedoch nur die niedrigsten 32 Bit oder 64 Bit, je nach gewünschter Genauigkeit.

## Prefixes suffixes

See: [1]

| Instruction  | Description                                    | Mnemonics      |
| ---          | ---                                            | ---            |
| si ???       |                                                |                |
| ss	       | Scalar Single — 1 × 32-bit float	            | addss, movss   |
| sd	       | Scalar Double — 1 × 64-bit double	            | addsd, movsd   |
| ps	       | Packed Single — 4 × 32-bit floats in parallel	| addps, mulps   |
| pd	       | Packed Double — 2 × 64-bit doubles in parallel	| addpd, mulpd   |
| b	           | Bytes (8-bit)	                                | paddb, pcmpeqb |
| w	           | Words (16-bit)	                                | paddw, pcmpeqw |
| d	           | Doublewords (32-bit)	                        | paddd, pcmpeqd |
| q	           | Quadwords (64-bit)	                            | paddq          |
| dq / dqu	   | Double-quadword (128-bit)	                    | movdqa, movdqu |

```
si	        (= signed integer) vorzeichenbehaftete Ganzzahl
ss	        (= signed/scalar single precision) 32-Bit-Gleitkommazahl
sd	        (= signed double precision) 64-Bit-Gleitkommazahl
```

## Conversions (in SSE2)

```
cvtxx2yy    - no truncate, with rounding
cvttxx2si   - truncate, no rounding
```

Es gibt eine ähnliche Familie von Instruktionen mit dem Format cvttxx2si (mit einem zusätzlichen t), die das Ergebnis immer abschneidet.

xx placeholder for source.
yy placeholder for target.

```
cvtsi2ss xmm0, eax      ; converts a 32-bit signed integer to a single-precision floating-point
cvtsd2si rax, xmm1      ; converts a double-precision floating-point to a 64-bit signed integer

cvtsi2sd xmm0, eax      ; converts a 32-bit signed integer to a double-precision floating-point
cvtsi2ss xmm0, rax      ; converts a 64-bit signed integer to a single-precision floating-point
cvtss2si rax, xmm0      ; converts a single-precision floating-point to a 64-bit signed integer
cvtsd2si eax, xmm0      ; converts a double-precision floating-point to a 32-bit signed integer
```

# SSE2 Instructions

## cvtsd2si - double to integer

cvtsd2si can convert both to 32 bit integers (e.g. in cvtsd2si eax, xmm0) or to 64 bit integers (e.g. in cvtsd2si rax, xmm0).

The conversion uses rounding instead of truncation (cvttsd2si).

"When a conversion is inexact, the value returned is rounded according to the rounding control bits in the MXCSR register."

```
cvtsd2si eax, xmm0
cvtsd2si rax, xmm0
```

## cvttsd2si - Convert With Truncation Scalar Double Precision Floating-Point Value to SignedInteger

https://www.felixcloutier.com/x86/cvttsd2si

Instead of convert with rounding (cvtsd2si), this instruction performs truncation during conversion.

## cvtsi2sd - integer to double

```
cvtsd2si eax, xmm0
cvtsd2si rax, xmm0
```

## movaps - Move Aligned Packed Single Precision Floating-Point Values

https://www.felixcloutier.com/x86/movapd - Move Aligned Packed Double Precision Floating-Point Values
https://www.felixcloutier.com/x86/movaps - Move Aligned Packed Single Precision Floating-Point Values
https://www.felixcloutier.com/x86/movdqa:vmovdqa32:vmovdqa64 - Move Aligned Packed Integer Values

It's movapd, movaps, or movdqa

```
movaps xmm3, xmm0
```

They all do the same thing, but there's a catch:

movapd and movaps operate in the floating-point domain.
movdqa operates in the integer domain
Use the appropriate one according to your datatype to avoid domain-changing stalls.

Also, there's no reason to use movapd. Always use movaps instead because movapd takes an extra byte to encode.

## movsd - SSE2 Legacy mov

https://www.felixcloutier.com/x86/movsd

Transfer a double (precision floating point) value between memory and registers.

*Side Note*: There is no version of movsd which takes an immedate value as an operand!
It only handles registers and memory.

```
    .data
float_var_1 REAL8 1000.0

    .code
main PROC
    movsd xmm0, real8 ptr [float_var_1]
main ENDP

END
```

## movss - Move or Merge Scalar Single Precision Floating-Point Value

https://www.felixcloutier.com/x86/movss

MOVSS (Move Scalar Single-Precision) is an x86/x86-64 SSE instruction that copies a single 32-bit value (typically a float) between an XMM register and memory, or between two XMM registers.

## mulsd - Multiply Scalar Double Precision Floating-Point Value

https://www.felixcloutier.com/x86/mulsd

## pxor - xor for packed integer

PXOR xmm1, xmm2/m128

performs a bitwise logical exclusive-OR (XOR) on packed integer operands.

Clear a xmm register

```
pxor xmm0, xmm0
```

## ucomisd - Unordered Compare Scalar Double Precision Floating-Point Values and Set EFLAGS

https://www.felixcloutier.com/x86/ucomisd

Unordered compare of the double precision floating-point values in the low quadwords of operand 1 (first operand) and operand 2 (second operand). It sets EFLAGS and can be used in conditional branch instructions which inspect the EFLAGS.

```
pxor    xmm1, xmm1
ucomisd xmm0, xmm1
jnbe    positive ; Jump if Not Below or Equal
```

## vmovsd - mov scalar double

vmovsd is an (AVX/AVX-512) instruction, not a SSE2 instruction!

```
    .data
    myVar REAL8  1.0f       ; 0x3F800000

    .code
main PROC

    ; load constant into xmm0
    vmovsd xmm0, real8 ptr[myVar]

    ; return 0
    xor rax, rax
    mov eax, 0

    ret
main ENDP

END

```

# Working with float and double precision values

## Transfer of data

![Transfers](../res/images/floating_point_instructions_nano_banana.jpg "Transfers")

There are no instructions which transfer immediate values into SSE2 registers directly as is possible with general purpose registers.

## Loading immediate float and double values into registers

Side Note: There is no version of movsd which takes an immedate value as an operand!
It only handles registers and memory.

https://stackoverflow.com/questions/74757930/is-it-possible-to-load-a-floating-point-immediate-value-into-a-register-using-lo
As the user in this question states in the comments:

"@fuz Let's say I want to store a variable `x' with the value 7 on the stack frame of the main function. Obviously, I would make space for eight bytes on the stack and move 7 into the appropriate location. I'd like to be able to do the same thing with floating point values, e.g., storing 7.25 on the stack. –
TheSinisterStone, Dec 11, 2022 at 2:27"

The reply is:

"Are you asking how to get the assembler to let you write 7.25 in the as source, and have it encode that into a floating-point bit-pattern for you, instead of having to write push $0x40e80000 / flds (%esp)? (h-schmidt.net/FloatConverter/IEEE754.html). GAS probably doesn't have that, but NASM does, mov rdx, __?float64?__(7.25) Use of NASM's __?float?__ macros – Peter Cordes, Dec 11, 2022 at 2:29"

An immediate has to be loaded to memory first and then from memory it has to be loaded into a register.

To load an immedate into memory, it can be defined in the .data section which immediately places
it into memory on application starts.

A second way is to transfer an immediate from assembly code over the stack into an SSE2 register.
This takes several intermediary steps but you do not have to define a constant in the data section.
If the value is a 64 bit double precision value, then it cannot be moved onto the stack using a
simple mov command since mov only handles 32 bit immediate values when moving into memory!

Note: even AI knows no better way! It will also output the bit-pattern for double numbers. It has no MASM macro trick under it's sleeves.

Given the question: "MASM convert a double value into IEEE 754 representation without defining a constant in the .data section first" AI will answer with the following snippet:

```
1. x64 MASM (Using MOV and MOVQ)

In 64-bit MASM, you can move the 64-bit IEEE 754 hex value directly into a general-purpose register (RAX), and then transfer the raw bits to an XMM register using MOVQ.

Example: Loading 3.141592653589793 (0x400921FB54442D18)

MASM

.code
main PROC
    ; Load the 64-bit IEEE 754 hex pattern into a general-purpose register
    mov rax, 400921FB54442D18h

    ; Move the raw bits into xmm0 (no conversion, just bit-copy)
    movq xmm0, rax

    ; xmm0 now holds the double 3.141592653589793
    ret
main ENDP
END
```

The solution is to use mov on a register instead of an immediate because it can move 64 values from
registers to memory (stack). Now a new problem is created: moving the 64 bit double precision immediate
into a register. In order to do that, first convert the double decimal representation 7.25 for example
into IEEE 754 format: 0x401D000000000000 (Use the online converter for 64bit double: https://www.binaryconvert.com/result_double.html?decimal=055046050053) (Use the online converter for 32bit float: https://www.h-schmidt.net/FloatConverter/IEEE754.html).

You can also use rust to do the conversion:

```
let x: f32 = 123.45;
//let x: f32 = 3.141592653589793;
let bits_hex = format!("{:08X}", x.to_bits());
println!("bits_hex: {}", bits_hex);

let d: f64 = 7.25;
//let d: f64 = 3.141592653589793;
let d_bits_hex = format!("{:016X}", d.to_bits());
println!("d_bits_hex: {}", d_bits_hex);
```

Now, given the IEEE 754 format move that value into a 64 bit general purpose register (rax for example). From rax, move it onto the stack memory. From stack memory move it into the SSE2 register xmm0 for example:

```
mov rax, 401D000000000000h
mov qword ptr [rbp-4], rax
movsd xmm0, real8 ptr [rbp-4]
```

Another way is to place a decimal immediate into a general purpose register and then *CONVERT* it
into a SSE2 register:

```
    mov rax, 1000
    cvtsi2sd xmm0, rax  ; convert int to double (not the movsd instruction)
```

# Printing floating point

https://stackoverflow.com/questions/61367442/how-to-print-floating-point-numbers-in-assembly-without-c-library

https://stackoverflow.com/questions/51052417/how-does-printf-extract-digits-from-a-floating-point-number

* Inspired by "How to Print Floating-Point Numbers Accurately" by
* Guy L. Steele, Jr. and Jon L. White [Proc. ACM SIGPLAN '90, pp. 112-126].

https://ampl.com/_archive/first-website/REFS/rounding.pdf


## Naive Implementation

The naive implementation is inspired by https://stackoverflow.com/questions/61367442/how-to-print-floating-point-numbers-in-assembly-without-c-library

The original code is listed below. It is for Linux x86 64 with gas syntax (I think).

The function uses the tried-and-tested method of dividing a number by 10 and printing the
modulo part until the entire number has vanished by consecutive divisions. The problem is that
digits are produced in reverse order and printing numbers directly will print the number
in inverted order. To get around the inversion problem, srilakshmikanthanp uses the rsi
pointer on the stack to push digits before printing. By pushing digits and printing them
in reverse order later, srilakshmikanthanp reverses the reverse and the number is printed
in correct order.

In the Microsoft Windows Visual Studio MASM version, it is a problem to use rsi since
the value stored at rsi in memory is overriden
with zeroes by the putchar function from ucrt.lib for some reason! I have no idea why!
The solution choosen is to use rsp instead of rsi because rsp and respctive memory
remains unmodified by calls to putchar.

srilakshmikanthanp's algorithm performs two steps. The first step prints the integral part of the real number, the second step prints the fractional part of the real number.

The fractional part is only printed with 5 digits. The fractional part is rounded. This means
that the printed value is NOT ACCURATE! This is a naive implementation for testing only!

1. Check if the float is negative. If it is, multiply by -1 to make it positive. If the number
was negative, push a '-' character onto the stack.
1. Take the float and convert it to an integer. First print the integer to output the integral part of the float. Divide it by 10 in a loop until it is gone and on each iteration, convert the remainder digit to an ASCII char and push that ASCII char to the stack.
1. Once the integral part is pushed, push a dot character.
1. Pop ASCII characters from the stack and call putchar to print them until rsp equals rbp, meaning until all characters pushed have been popped which is when the base pointer and the stack pointer point to the same cell.
1. multiply the fractional part by 100000 to make 5 digits integral. Round that integral. Print the integral part (same strategy as outlined above this time without sign or dot character!)

MASM Version:

```
includelib kernel32.lib
includelib user32.lib
includelib ucrt.lib
includelib vcruntime.lib

.data

;temp real8 5.4321
;temp real8 7.654321
;temp real8 987.654321

temp real8 123456789.123456789

;temp real8 -5.4321
;temp real8 -7.654321
;temp real8 -987.654321

;fmtStr2 byte 'Result is: %f', 10, 0
;format: .ascii "Your number is: %f\n\0"

minus_one dword -1

.code

extern putchar: proc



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
    mov             r8              ,       0

    ; r9 is 1 if the float is negative, initalize with zero
    mov             r9              ,       0

    pxor            xmm1            ,       xmm1            ; clear xmm1, set to zero
    ucomisd         xmm0            ,       xmm1            ; compare xmm0 (parameter) to xmm1 (zero)
    jnbe            positive                                ; if xmm0 is positive, skip to label

negative:
    mov             r9              ,       1               ; remember negative

    ; invert value in xmm0
    sub rsp, 4                                              ; make space for a dword
    mov             dword ptr [rsp] ,       -1
    cvtsi2ss        xmm1            ,       dword ptr [rsp] ; convert int to float
    mulsd           xmm0            ,       xmm1            ; invert xmm0, make it positive
    add rsp, 4                                              ; remove space for a qword

positive:
    xor             rax             ,       rax             ; clear rax

    ; convert double to int with truncation (instead of rounding)
    ;cvttsd2si       eax             ,       xmm0
    cvttss2si       eax             ,       xmm0

    mov             rdi             ,       10              ; load value 10 into rdi

    ; a dot goes to the very bottom of the print stack so it is printed last
    ; then the digits are pushed in reverse order so they are printed in correct order
    ; lastly, a minus sign is pushed if the number is negative so that it is printed first

    ; [STACK_PRINT] push character onto the stack
    dec rsp
    mov byte ptr [rsp], '.'

; loop
while1:

    ; clear rdx to zero because it will store the result of the division
    xor             rdx             ,       rdx

    ; https://treeniks.github.io/x86-64-simplified/instructions/binary-arithmetic-instructions/div.html
    ; Unsigned divide RDX:RAX by r/m64
    ; INPUT:
    ; This instruction implicitly divides the value in RDX:RAX by the argument (rdi)
    ; rdi still contains the value 10
    ; OUTPUT:
    ; RAX = Quotient, RDX = Remainder
    div             rdi

    ; convert digit to ASCII character for printing
    add             rdx             ,       48

    ; [STACK_PRINT] push character onto the stack
    dec rsp
    mov [rsp], dl

    ; check if rax is consumed
    cmp rax, 0

    ; if there are still digits to print inside rax, continue the loop
    jnbe            while1

    ; if the xmm0 is negative, put a '-' character into the string buffer
    ; otherwise directly continue to print
    cmp             r9              ,       1
    jne             print

    ; [STACK_PRINT] push character onto the stack
    ;dec             rsi
    ;mov             byte ptr [rsi]  ,      '-'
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
    jne             print_integral_part

; End of output of value left of decimal point
;------------------------------------------------------------------------------------------
; Start of output of value right of decimal point

second_part:
    ; remove the non-fractional part of the float number by
    ; converting the number to an integer using trunction
    ; and then subtracting the integer part from the entire number
    ; to only have the fractional part left
    xor             rax             ,       rax
    ;cvttsd2si       eax             ,       xmm0
    cvttss2si       eax             ,       xmm0
    ;cvtsi2sd        xmm1            ,       eax
    cvtsi2ss        xmm1            ,       eax
    subsd           xmm0            ,       xmm1

    ; xmm0 now contains the fractional part without the integer part

    ; multiply the fractional part by 100000 which shifts it to the left until
    ; five digits are shown as integer part
    ; example: 0.123456789 -> 12345.6789 (= 1.23456789e+4)
    mov             rax             ,       100000

    ; perform the multiplication between the value in rax and the value in xmm0
    ; rax goes into xmm1, xmm0 and xmm1 are multiplied, result goes into xmm0
    cvtsi2sd        xmm1            ,       eax
    ;cvtsi2ss        xmm1            ,       eax
    mulsd           xmm0            ,       xmm1
    xor             rax             ,       rax

    ; convert xmm0 into eax with rounding
    ;cvtsd2si        eax             ,       xmm0
    cvtss2si        eax             ,       xmm0

    mov             rdi             ,       10

    ; setup a copy of the stack pointer
    mov             rsi             ,       rsp
    ;lea             rsi             ,       [rsp-8]
while2:

    ; exact same code as in while1 to print an integer to screen!
    xor             rdx             ,       rdx
    div             rdi

    ; convert digit to ASCII char
    add             rdx             ,       48

    ; [STACK_PRINT]
    dec rsp
    mov [rsp], dl

    ; check if rax is completely printed
    cmp             rax             ,       0

    jnbe            while2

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
    jne             print_fractional_part

end_part:

    ; epilog - restore stack pointer
    mov rsp, rbp
    pop rbp

    ret

print_float32 ENDP

; SOURCE:
;   https://stackoverflow.com/questions/61367442/how-to-print-floating-point-numbers-in-assembly-without-c-library
; DESCRIPTION:
;   Print the double stored in xmm0.
;   This function cannot print single precision float!
;   To print a single precision float, use print_float32
; ARGUMENTS / INPUT:
;   put double to print into xmm0
; OUTPUT:
;   The function immediately prints the value in xmm0 as a side-effect and does not
;   return any value.
; IMPLEMENTATION:
;   Why are there 2 while loops? (while1 and while2)
;   The logic for this code is it first prints the fraction of the number before the
;   precision point by integer conversion (= while1). The it will print 5 digits after
;   precision point by multiplying by 100000 and again convert into integer and print (= while2).
;
;   It maybe works for larger numbers if I convert 64 bit float to 64 bit int (rax)
;   but I did not find the instruction to do this.
print_float64 PROC

    ; prelude - create stack frame
    push rbp ; save base of current stack frame to restore it later
    mov rbp, rsp ; set new base of new stack frame (to current stack pointer)

    ;dec rsp

    ; r8 ??? maybe the number of characters that have been pushed onto the stack
    mov             r8              ,       0

    ; r9 is 1 if the float is negative, initalize with zero
    mov             r9              ,       0

    pxor            xmm1            ,       xmm1            ; clear xmm1, set to zero
    ucomisd         xmm0            ,       xmm1            ; compare xmm0 (parameter) to xmm1 (zero)
    jnbe            positive                                ; if xmm0 is positive, skip to label

negative:
    mov             r9              ,       1               ; remember negative

    ; invert value in xmm0
    sub rsp, 8                                              ; make space for a qword
    mov             qword ptr [rsp] ,       -1
    cvtsi2sd        xmm1            ,       qword ptr [rsp] ; convert int to double
    mulsd           xmm0            ,       xmm1            ; invert xmm0, make it positive
    add rsp, 8                                              ; remove space for a qword

positive:
    xor             rax             ,       rax             ; clear rax

    ; convert double to int with truncation (instead of rounding)
    cvttsd2si       eax             ,       xmm0

    mov             rdi             ,       10              ; load value 10 into rdi

    ; a dot goes to the very bottom of the print stack so it is printed last
    ; then the digits are pushed in reverse order so they are printed in correct order
    ; lastly, a minus sign is pushed if the number is negative so that it is printed first

    ; [STACK_PRINT] push character onto the stack
    dec rsp
    mov byte ptr [rsp], '.'

; loop
while1:

    ; clear rdx to zero because it will store the result of the division
    xor             rdx             ,       rdx

    ; https://treeniks.github.io/x86-64-simplified/instructions/binary-arithmetic-instructions/div.html
    ; Unsigned divide RDX:RAX by r/m64
    ; INPUT:
    ; This instruction implicitly divides the value in RDX:RAX by the argument (rdi)
    ; rdi still contains the value 10
    ; OUTPUT:
    ; RAX = Quotient, RDX = Remainder
    div             rdi

    ; convert digit to ASCII character for printing
    add             rdx             ,       48

    ; [STACK_PRINT] push character onto the stack
    dec rsp
    mov [rsp], dl

    ; check if rax is consumed
    cmp rax, 0

    ; if there are still digits to print inside rax, continue the loop
    jnbe            while1

    ; if the xmm0 is negative, put a '-' character into the string buffer
    ; otherwise directly continue to print
    cmp             r9              ,       1
    jne             print

    ; [STACK_PRINT] push character onto the stack
    ;dec             rsi
    ;mov             byte ptr [rsi]  ,      '-'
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
    jne             print_integral_part

; End of output of value left of decimal point
;------------------------------------------------------------------------------------------
; Start of output of value right of decimal point

second_part:
    ; remove the non-fractional part of the float number by
    ; converting the number to an integer using trunction
    ; and then subtracting the integer part from the entire number
    ; to only have the fractional part left
    xor             rax             ,       rax
    cvttsd2si       eax             ,       xmm0
    cvtsi2sd        xmm1            ,       eax
    subsd           xmm0            ,       xmm1

    ; xmm0 now contains the fractional part without the integer part

    ; multiply the fractional part by 100000 which shifts it to the left until
    ; five digits are shown as integer part
    ; example: 0.123456789 -> 12345.6789 (= 1.23456789e+4)
    mov             rax             ,       100000

    ; perform the multiplication between the value in rax and the value in xmm0
    ; rax goes into xmm1, xmm0 and xmm1 are multiplied, result goes into xmm0
    cvtsi2sd        xmm1            ,       eax
    mulsd           xmm0            ,       xmm1
    xor             rax             ,       rax

    ; convert xmm0 into eax with rounding
    cvtsd2si        eax             ,       xmm0

    mov             rdi             ,       10

    ; setup a copy of the stack pointer
    mov             rsi             ,       rsp
    ;lea             rsi             ,       [rsp-8]
while2:

    ; exact same code as in while1 to print an integer to screen!
    xor             rdx             ,       rdx
    div             rdi

    ; convert digit to ASCII char
    add             rdx             ,       48

    ; [STACK_PRINT]
    dec rsp
    mov [rsp], dl

    ; check if rax is completely printed
    cmp             rax             ,       0

    jnbe            while2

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
    jne             print_fractional_part

end_part:

    ; epilog - restore stack pointer
    mov rsp, rbp
    pop rbp

    ret

print_float64 ENDP





main PROC
    ; prelude - create stack frame
    push rbp ; save base of current stack frame to restore it later
    mov rbp, rsp ; set new base of new stack frame (to current stack pointer)

    ; Function Preamble - save space on stack for all local variables - [AsmAstConversionVisitor::visit_tacky_function()]
    ; Updated in AsmAstFixupVisitor::visit_asm_ast_function()
    sub rsp, 40

    pxor xmm0, xmm0
    ; load constant into xmm0
    vmovsd xmm0, real8 ptr[temp]
    call print_float64

    ; return 0
    xor rax, rax
    mov rax, rcx

    ; epilog - restore stack pointer
    mov rsp, rbp
    pop rbp

    ; pops the return address from the top of the stack into the instruction pointer (EIP/RIP)
    ret
main ENDP

end
```

Original version by srilakshmikanthanp

```
global print_float64
section .text
    print_float64:

        mov             r9              ,        0
        mov             r8              ,        0

        pxor            xmm1            ,        xmm1
        ucomisd         xmm0            ,        xmm1
        jnbe            .positive
        mov             r9              ,        1
        lea             rsi             ,        [rsp-8]
        mov        qword[rsi]           ,        -1
        cvtsi2sd        xmm1            ,        [rsi]
        mulsd           xmm0            ,        xmm1
    .positive:

        xor             rax             ,       rax
        cvttsd2si       eax             ,       xmm0
        mov             rdi             ,       10
        mov             rsi             ,       rsp
        dec             rsi
        mov         byte[rsi]           ,       '.'
    .while1:
        xor             rdx             ,       rdx
        div             rdi
        add             rdx             ,       48
        dec             rsi
        mov             [rsi]           ,       dl
        cmp             rax             ,       0
        jnbe            .while1

        cmp             r9              ,       1
        jne             .print
        dec             rsi
        mov         byte[rsi]           ,      '-'
    .print:
        mov             rax             ,       1
        mov             rdi             ,       1
        mov             rdx             ,       rsp
        sub             rdx             ,       rsi
        syscall

        mov             rax             ,       rsp
        sub             rax             ,       rsi
        add             r8              ,       rax

;------------------------------------------------------------------------------------------

        xor             rax             ,       rax
        cvttsd2si       eax             ,       xmm0
        cvtsi2sd        xmm1            ,       eax
        subsd           xmm0            ,       xmm1

        mov             rax             ,       100000
        cvtsi2sd        xmm1            ,       eax
        mulsd           xmm0            ,       xmm1
        xor             rax             ,       rax
        cvtsd2si        eax             ,       xmm0

        mov             rdi             ,       10
        mov             rsi             ,       rsp
    .while2:
        xor             rdx             ,       rdx
        div             rdi
        add             rdx             ,       48
        dec             rsi
        mov             [rsi]           ,       dl
        cmp             rax             ,       0
        jnbe            .while2

        mov             rax             ,       1
        mov             rdi             ,       1
        mov             rdx             ,       rsp
        sub             rdx             ,       rsi
        syscall

        mov             rax             ,       rsp
        sub             rax             ,       rsi
        add             rax             ,       r8

        ret
```

# Samples

## Add Binary Operation on several Doubles organized in an array

```
    .data

    ALIGN 16
    vecA REAL8 1.5, 2.5

    ALIGN 16
    vecB REAL8 10.0, 20.0

    .code

AddDoubles PROC
    ; RCX = pointer to 16-byte aligned double[2] a
    ; RDX = pointer to 16-byte aligned double[2] b
    movapd  xmm0, XMMWORD PTR [rcx]
    addpd   xmm0, XMMWORD PTR [rdx]
    movapd  XMMWORD PTR [rcx], xmm0
    ret
AddDoubles ENDP

main PROC
    ; prelude - create stack frame
    push rbp ; save base of current stack frame to restore it later
    mov rbp, rsp ; set new base of new stack frame (to current stack pointer)

    ; Function Preamble - save space on stack for all local variables - [AsmAstConversionVisitor::visit_tacky_function()]
    ; Updated in AsmAstFixupVisitor::visit_asm_ast_function()
    sub rsp, 40

    lea     rcx, vecA           ; 1st argument: pointer to a
    lea     rdx, vecB           ; 2nd argument: pointer to b
    call    AddDoubles          ; vecA now holds { 11.5, 22.5 }

    ; return 0
    xor rax, rax
    mov rax, rcx

    ; epilog - restore stack pointer
    mov rsp, rbp
    pop rbp

    ; pops the return address from the top of the stack into the instruction pointer (EIP/RIP)
    ret
main ENDP

END
```
