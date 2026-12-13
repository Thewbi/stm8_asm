includelib kernel32.lib
includelib user32.lib
includelib ucrt.lib

extern putchar: proc
extern getchar: proc
extern fopen: proc
extern malloc: proc
extern CreateFileA: proc
extern OpenFile: proc
extern WriteFile: proc
extern ReadFile: proc
extern ExitProcess: proc
extern GetModuleHandleW:PROC
extern LoadCursorW:PROC
extern LoadIconW:PROC
extern RegisterClassExW:PROC
extern CreateWindowExW:PROC
extern ShowWindow:PROC
extern UpdateWindow:PROC
extern DefWindowProcW:PROC
extern PostQuitMessage:PROC
extern GetMessageW:PROC
extern TranslateMessage:PROC
extern DispatchMessageW:PROC
extern GetLastError:PROC

    .data
align 2
_5964023738205876959 DW 'G','L','S','a','m','p','l','e', 00h
align 2
_1418621675300209839 DW 'L','e','a','r','n',' ','t','o',' ','P','r','o','g','r','a','m',' ','W','i','n','d','o','w','s', 00h
; UTF-16LE Unicode string ("MyClass" + null terminator)
align 2 ; needs to be 2 byte aligned otherwise windows functions fail
szClassName dw 'M','y','C','l','a','s','s', 0

    .code





main PROC

    ; prelude - create stack frame
    push rbp ; save base of current stack frame to restore it later
    mov rbp, rsp ; set new base of new stack frame (to current stack pointer)

    ; Function Preamble - save space on stack for all local variables - [AsmAstConversionVisitor::visit_tacky_function()]
    ; Updated in AsmAstFixupVisitor::visit_asm_ast_function()
    sub rsp, 224

    ; FunctionCall - Allocate space for parameters that need to go onto the stack according to the ABI - [AsmAstConversionVisitor::visit_tacky_fun_call_system_v_abi()]
    sub rsp, 32
    mov rcx, 0    ; asm_ast_instruction.id: '3'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    call GetModuleHandleW
    add rsp, 32  ; remove stack frame
    mov qword ptr [rbp-8], rax    ; asm_ast_instruction.id: '6'    ; mov EAX into TACKY dst variable Variable(userdef_var.25)
    mov dword ptr [rbp-88+0], 80    ; asm_ast_instruction.id: '7'    ; mov for CopyToOffset(src, dst, offset)
    mov dword ptr [rbp-88+4], 3    ; asm_ast_instruction.id: '8'    ; mov for CopyToOffset(src, dst, offset)
    lea rbx,  [DefWindowProcW]     ;     ; lea for GetAddress()
    mov qword ptr [rbp-96], rbx    ; asm_ast_instruction.id: '10'    ; lea cannot load into mem, so it loads into reg. This move loads reg into dest mem
    mov r10, qword ptr [rbp-96]    ; asm_ast_instruction.id: '11'    ; mov for CopyToOffset(src, dst, offset) ; Added by FixupVistor - clone 1
    mov qword ptr [rbp-88+8], r10    ; asm_ast_instruction.id: '11'    ; mov for CopyToOffset(src, dst, offset)
    mov dword ptr [rbp-88+16], 0    ; asm_ast_instruction.id: '12'    ; mov for CopyToOffset(src, dst, offset)
    mov dword ptr [rbp-88+20], 0    ; asm_ast_instruction.id: '13'    ; mov for CopyToOffset(src, dst, offset)
    mov r10, qword ptr [rbp-8]    ; asm_ast_instruction.id: '14'    ; mov for CopyToOffset(src, dst, offset) ; Added by FixupVistor - clone 1
    mov qword ptr [rbp-88+24], r10    ; asm_ast_instruction.id: '14'    ; mov for CopyToOffset(src, dst, offset)
    mov qword ptr [rbp-88+32], 0    ; asm_ast_instruction.id: '15'    ; mov for CopyToOffset(src, dst, offset)
    mov qword ptr [rbp-88+40], 0    ; asm_ast_instruction.id: '16'    ; mov for CopyToOffset(src, dst, offset)
    mov qword ptr [rbp-88+48], 0    ; asm_ast_instruction.id: '17'    ; mov for CopyToOffset(src, dst, offset)
    mov qword ptr [rbp-88+56], 0    ; asm_ast_instruction.id: '18'    ; mov for CopyToOffset(src, dst, offset)
    lea rbx,  [_5964023738205876959]     ;     ; lea for GetAddress()
    mov qword ptr [rbp-104], rbx    ; asm_ast_instruction.id: '21'    ; lea cannot load into mem, so it loads into reg. This move loads reg into dest mem
    mov r10, qword ptr [rbp-104]    ; asm_ast_instruction.id: '22'    ; mov for CopyToOffset(src, dst, offset) ; Added by FixupVistor - clone 1
    mov qword ptr [rbp-88+64], r10    ; asm_ast_instruction.id: '22'    ; mov for CopyToOffset(src, dst, offset)
    mov qword ptr [rbp-88+72], 0    ; asm_ast_instruction.id: '23'    ; mov for CopyToOffset(src, dst, offset)
    lea rbx, qword ptr [rbp-88]    ;     ; lea for AddrOf()
    mov qword ptr [rbp-112], rbx    ; asm_ast_instruction.id: '25'    ; addrOf() - step 2 - move from temp reg into dest.

    ; FunctionCall - Allocate space for parameters that need to go onto the stack according to the ABI - [AsmAstConversionVisitor::visit_tacky_fun_call_system_v_abi()]
    sub rsp, 32
    mov rcx, qword ptr [rbp-112]    ; asm_ast_instruction.id: '27'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    call RegisterClassExW
    add rsp, 32  ; remove stack frame
    mov qword ptr [rbp-120], rax    ; asm_ast_instruction.id: '30'    ; mov EAX into TACKY dst variable Variable(userdef_var.27)
    lea rbx,  [_5964023738205876959]     ;     ; lea for GetAddress()
    mov qword ptr [rbp-128], rbx    ; asm_ast_instruction.id: '32'    ; lea cannot load into mem, so it loads into reg. This move loads reg into dest mem
    lea rbx,  [_1418621675300209839]     ;     ; lea for GetAddress()
    mov qword ptr [rbp-136], rbx    ; asm_ast_instruction.id: '35'    ; lea cannot load into mem, so it loads into reg. This move loads reg into dest mem

    ; FunctionCall - Allocate space for parameters that need to go onto the stack according to the ABI - [AsmAstConversionVisitor::visit_tacky_fun_call_system_v_abi()]
    ;sub rsp, 112
    xor rcx, rcx
    mov ecx, 0    ; asm_ast_instruction.id: '37'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    mov rdx, qword ptr [rbp-128]    ; asm_ast_instruction.id: '38'    ; [TARGET:REGISTER] push/mov fun_call argument 1
    mov r8, qword ptr [rbp-136]    ; asm_ast_instruction.id: '39'    ; [TARGET:REGISTER] push/mov fun_call argument 2
    xor r9, r9
    mov r9d, 268435456    ; asm_ast_instruction.id: '40'    ; [TARGET:REGISTER] push/mov fun_call argument 3

    ;mov dword ptr [rsp+76], 2147483648    ; asm_ast_instruction.id: '41'    ; [TARGET:STACK] push/mov fun_call argument 4
    ;mov dword ptr [rsp+72], 2147483648    ; asm_ast_instruction.id: '42'    ; [TARGET:STACK] push/mov fun_call argument 5
    ;mov dword ptr [rsp+68], 2147483648    ; asm_ast_instruction.id: '43'    ; [TARGET:STACK] push/mov fun_call argument 6
    ;mov dword ptr [rsp+64], 2147483648    ; asm_ast_instruction.id: '44'    ; [TARGET:STACK] push/mov fun_call argument 7
    ;mov qword ptr [rsp+56], 0    ; asm_ast_instruction.id: '45'    ; [TARGET:STACK] push/mov fun_call argument 8
    ;mov qword ptr [rsp+48], 0    ; asm_ast_instruction.id: '46'    ; [TARGET:STACK] push/mov fun_call argument 9
    ;mov r10, qword ptr [rbp-8]    ; asm_ast_instruction.id: '47'    ; [TARGET:STACK] push/mov fun_call argument 10 ; Added by FixupVistor - clone 1
    ;mov qword ptr [rsp+40], r10    ; asm_ast_instruction.id: '47'    ; [TARGET:STACK] push/mov fun_call argument 10
    ;mov qword ptr [rsp+32], 0    ; asm_ast_instruction.id: '48'    ; [TARGET:STACK] push/mov fun_call argument 11

    ; push parameters onto the stack in reverse order
    push  0
    mov r10, qword ptr [rbp-8]
    push  r10
    push  0
    push  0

    push  80000000h
    push  80000000h
    push  80000000h
    push  80000000h

    sub   rsp, 20h ; shadow space
    call CreateWindowExW
    add   rsp, 20h ; shadow space
    add rsp, 48  ; remove stack frame
    add rsp, 32  ; remove stack frame
    mov qword ptr [rbp-144], rax    ; asm_ast_instruction.id: '52'    ; mov EAX into TACKY dst variable Variable(userdef_var.28)
    mov rcx, qword ptr [rbp-144]    ; asm_ast_instruction.id: '53'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    xor rdx, rdx
    mov edx, 1    ; asm_ast_instruction.id: '54'    ; [TARGET:REGISTER] push/mov fun_call argument 1
    call ShowWindow
while_449_continue_label:
    lea rbx, qword ptr [rbp-184]    ;     ; lea for AddrOf()
    mov qword ptr [rbp-192], rbx    ; asm_ast_instruction.id: '58'    ; addrOf() - step 2 - move from temp reg into dest.

    ; FunctionCall - Allocate space for parameters that need to go onto the stack according to the ABI - [AsmAstConversionVisitor::visit_tacky_fun_call_system_v_abi()]
    sub rsp, 32
    mov rcx, qword ptr [rbp-192]    ; asm_ast_instruction.id: '60'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    mov rdx, 0    ; asm_ast_instruction.id: '61'    ; [TARGET:REGISTER] push/mov fun_call argument 1
    xor r8, r8
    mov r8d, 0    ; asm_ast_instruction.id: '62'    ; [TARGET:REGISTER] push/mov fun_call argument 2
    xor r9, r9
    mov r9d, 0    ; asm_ast_instruction.id: '63'    ; [TARGET:REGISTER] push/mov fun_call argument 3
    call GetMessageW
    add rsp, 32  ; remove stack frame
    mov dword ptr [rbp-196], eax    ; asm_ast_instruction.id: '66'    ; mov EAX into TACKY dst variable Variable(tmp.46)
    cmp dword ptr [rbp-196], 0    ; JumpIfZero
    je while_449_end_label
    lea rbx, qword ptr [rbp-184]    ;     ; lea for AddrOf()
    mov qword ptr [rbp-204], rbx    ; asm_ast_instruction.id: '70'    ; addrOf() - step 2 - move from temp reg into dest.
    mov rcx, qword ptr [rbp-204]    ; asm_ast_instruction.id: '71'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    call TranslateMessage
    lea rbx, qword ptr [rbp-184]    ;     ; lea for AddrOf()
    mov qword ptr [rbp-212], rbx    ; asm_ast_instruction.id: '74'    ; addrOf() - step 2 - move from temp reg into dest.

    ; FunctionCall - Allocate space for parameters that need to go onto the stack according to the ABI - [AsmAstConversionVisitor::visit_tacky_fun_call_system_v_abi()]
    sub rsp, 32
    mov rcx, qword ptr [rbp-212]    ; asm_ast_instruction.id: '76'    ; [TARGET:REGISTER] push/mov fun_call argument 0
    call DispatchMessageW
    add rsp, 32  ; remove stack frame
    jmp while_449_continue_label
while_449_end_label:
    xor rax, rax
    mov eax, 0    ; asm_ast_instruction.id: '81'    ; Generated by the Return keyword in TackyToIntermediateAsmConversionVisitor

    ; epilog - restore stack pointer
    mov rsp, rbp
    pop rbp

    ; pops the return address from the top of the stack into the instruction pointer (EIP/RIP)
    ret
main ENDP

END
