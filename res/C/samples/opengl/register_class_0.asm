; res\C\samples\opengl\register_class_0.asm

; This example shows that it is possible to call RegisterClassExW()
; with only the following fields of a WNDCLASSEXW structure filled
; - cbSize
; - hInstance
; - windowProc
; - szClassName (needs to be wide characters)
;
; All other fields can be set to zero! Make sure to zero out
; the entire struct in order to be on the safe side and not
; pass garbage to RegisterClassExW()
;
; It is allowed to use the DefaultWindowProc! The user does not
; have to define their own window proc!

includelib kernel32.lib
includelib user32.lib

extern GetModuleHandleW : proc
extern DefWindowProcW   : proc
extern RegisterClassExW : proc
extern ExitProcess      : proc

    .data
; UTF-16LE Unicode string ("MyClass" + null terminator)
szClassName dw 'M','y','C','l','a','s','s', 0

    .code

; Question: So is the following correct? Before calling a
; windows calling convention function, I need to add at least
; 32 bytes (0x20) of shadow space and the rsp needs to be 16-byte aligned.
; My local parameters need to be at larger addresses than the shadow space.

; Yes, your understanding is completely correct.
; Before executing call to any Windows x64 function, RSP must be 16-byte aligned,
; the 32 bytes directly above RSP ([RSP+0] to [RSP+31]) must be reserved as shadow space,
; and your local variables must sit at higher memory addresses ([RSP+32] and above).

main PROC

    ; Function Entry Offset.
    ; When your function begins (or when the OS invokes your entry point),
    ; a call instruction has just pushed an 8-byte return address onto the stack,
    ; leaving RSP misaligned by 8 bytes (RSP % 16 == 8).

    ; save base of current stack frame to restore it later
    ; push another 8 byte to the stack
    ; RSP is 16-bit aligned afterwards
    push rbp

	;; Allocate 32 bytes of shadow space (32 is a multiple of 16. rsp is 16-bit aligned)
    ;;sub rsp, 28h       ; this works 28h == 40dec
    ;sub rsp, 32        ; this works
    ;;sub rsp, 40         ; this works

    ; prelude - create stack frame and shadow area
    ;push rbp           ; save base of current stack frame to restore it later
    mov rbp, rsp        ; set new base of new stack frame (to current stack pointer)

    ; Function Preamble - save space on stack for all local variables
    ; this local space is at larger addresses than the shadow space!
    ; the shadow space is at least 32-byte and needs to be at [rsp+0] to [rsp+31]
    ; Then the local stack parameters are from [rsp+32] - [rsp+ ...]
    sub rsp, 80     ; 80 is multiple of 16. rsp is now 16-bit aligned

    ; Allocate 32 bytes of shadow space (32 is a multiple of 16. rsp is 16-bit aligned)
    ; the shadow space has to be the last area before calling a windows function!
    ; The windows function will not only decrement the stack counter and write into
    ; it's own new stack frame, but it is allowed to also access the shadow space which
    ; lives in your own stackspace!
    ;sub rsp, 28h       ; this works 28h == 40dec
    sub rsp, 32        ; this works
    ;sub rsp, 40         ; this works

    xor rcx, rcx
    mov ecx, 0                      ; asm_ast_instruction.id: '15'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    call GetModuleHandleW
    ;mov qword ptr [rbp-4], rax    ; asm_ast_instruction.id: '17'    ; mov EAX into TACKY dst variable Variable(userdef_var.10)

    ; remove shadow space
    add rsp, 32

    mov rcx, rbp
    sub rcx, 80

    mov qword ptr [rcx+ 0], 00h
    mov qword ptr [rcx+ 8], 00h
    mov qword ptr [rcx+16], 00h
    mov qword ptr [rcx+24], 00h
    mov qword ptr [rcx+32], 00h
    mov qword ptr [rcx+40], 00h
    mov qword ptr [rcx+48], 00h
    mov qword ptr [rcx+56], 00h
    mov qword ptr [rcx+64], 00h
    mov qword ptr [rcx+72], 00h

    ; wc.hInstance = &hInstance;
    ;lea rbx, qword ptr [rbp-4]    ;     ; lea for AddrOf()
    mov qword ptr [rcx+24], rax    ; asm_ast_instruction.id: '26'    ; addrOf() - step 2 - move from temp reg into dest.

    ; wc.cbSize = 0x50;
    mov dword ptr [rcx+0], 80    ; asm_ast_instruction.id: '18'    ; mov for CopyToOffset(src, dst, offset)

    ; wc.style = 3;
    ;mov dword ptr [rbp-84+4], 3    ; asm_ast_instruction.id: '19'    ; mov for CopyToOffset(src, dst, offset)

    ; wc.lpfnWndProc = WndProc;
    ;lea rbx,  [WndProc]     ;     ; lea for GetAddress()
    ;mov qword ptr [rbp-92], rbx    ; asm_ast_instruction.id: '21'    ; lea cannot load into mem, so it loads into reg. This move loads reg into dest mem
    ;mov r10, qword ptr [rbp-92]    ; asm_ast_instruction.id: '22'    ; mov for CopyToOffset(src, dst, offset) ; Added by FixupVistor - clone 1
    ;mov qword ptr [rbp-84+16], r10    ; asm_ast_instruction.id: '22'    ; mov for CopyToOffset(src, dst, offset)
    lea rax, DefWindowProcW
    mov [rcx+8], rax

    ;wc.cbClsExtra = 0;
    ;mov dword ptr [rbp-84+20], 0    ; asm_ast_instruction.id: '23'    ; mov for CopyToOffset(src, dst, offset)

    ;wc.cbWndExtra = 0;
    ;mov dword ptr [rbp-84+24], 0    ; asm_ast_instruction.id: '24'    ; mov for CopyToOffset(src, dst, offset)

    ;wc.hIcon = 0;
    ;mov dword ptr [rbp-84+40], 0    ; asm_ast_instruction.id: '28'    ; mov for CopyToOffset(src, dst, offset)

    ; wc.hCursor = 0;
    ;mov dword ptr [rbp-84+48], 0    ; asm_ast_instruction.id: '29'    ; mov for CopyToOffset(src, dst, offset)

    ;wc.hbrBackground = COLOR_HOTLIGHT;
    ;mov dword ptr [rbp-84+56], 26    ; asm_ast_instruction.id: '30'    ; mov for CopyToOffset(src, dst, offset)

    ; wc.lpszMenuName = NULL;
    ;mov dword ptr [rbp-84+56], 0    ; asm_ast_instruction.id: '31'    ; mov for CopyToOffset(src, dst, offset)

    ; wc.lpszClassName = "GLSample";
    ;;lea rbx,  [_9871082405409145994]     ;     ; lea for GetAddress()
    lea rax, szClassName
    mov qword ptr [rcx+64], rax    ; asm_ast_instruction.id: '34'    ; lea cannot load into mem, so it loads into reg. This move loads reg into dest mem

    ;wc.hIconSmall = 0;
    ;mov dword ptr [rbp-84+72], 0    ; asm_ast_instruction.id: '35'    ; mov for CopyToOffset(src, dst, offset)

    ;lea rbx, qword ptr [rbp-84]    ;     ; lea for AddrOf()
    ;mov qword ptr [rbp-116], rbx    ; asm_ast_instruction.id: '37'    ; addrOf() - step 2 - move from temp reg into dest.

    ;xor rcx, rcx
    ;mov rcx, qword ptr [rbp-84]    ; asm_ast_instruction.id: '38'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    ;mov rcx, rbp
    ;sub rcx, 84

    sub rsp, 32 ; add shadow space
    call RegisterClassExW
    mov dword ptr [rbp-120], eax
    add rsp, 32 ; remove shadow space

    ;movsx r10, dword ptr [rbp-120]    ; TACKY SignExtend
    ;mov qword ptr [rbp-124], r10    ; asm_ast_instruction.id: '51'69420 MOVSX mov id = 51
    ;mov r10, qword ptr [rbp-124]    ; asm_ast_instruction.id: '42' ; Added by FixupVistor - clone 1
    ;mov qword ptr [rbp-132], r10    ; asm_ast_instruction.id: '42'
    xor rax, rax
    mov eax, 0    ; asm_ast_instruction.id: '43'    ; Generated by the Return keyword in TackyToIntermediateAsmConversionVisitor

    ; epilog - restore stack pointer
    mov rsp, rbp
    pop rbp

    ; pops the return address from the top of the stack into the instruction pointer (EIP/RIP)
    ret
main ENDP

END
