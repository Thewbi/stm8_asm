# Calling Windows Functions

In order to call windows functions (Win32 API) there are several things
to keep in mind, otherwise the function calls will not succeed.

When windows function calls fail, it is often hard to debug why they fail.
There might be several reasons. For example when calling RegisterClassExW(),
the provided structure to register might contain invalid fields or your
compiler performs invalid layout of the struct in memory or
rsp is not aligned correctly, or ... If you can exclude the rsp error, you are
one step closer to fixing the bug!

## alignment or rsp

Whenever you call a win function (RegisterClassExW, LoadIcon, GetModuleHandleW),
the stack pointer rsp has to be 16-byte aligned!

To align the rsp, subtract from the rsp until it is 16-byte aligned.

How do you know if the current rsp is aligned and how much to subtract?

One way is to realize that the main entry point is called by the operating system
which adheres to the same 16-byte aligned constraint. The operating system itself
makes sure that the rsp is 16-byte aligned, then executes the call instruction
to your main function.

The call instruction will push the return value (8 byte long pointer)
onto the stack and then modify the program counter to jump to your code.
Because call pushes the return value (8 byte long pointer), and push modifies
the stack pointer, the rsp is now not 16-byte aligned any more but it is off by
8 byte.

Knowing that rsp is initially 8 bytes off from perfect 16-byte alignment, you
can know organize your code so it tracks rsp and always makes sure that rsp
is 16-byte aligned before calling windows functions.

Another way is by looking at the last 4 bits. If they are 0, then the number is
16-byte aligned. In other words ```number % 16 == 0```.

One way to make the rsp 16-byte aligned immediately is to start main by
```
push rbp
```
The old base pointer is pushed to the stack. push modifies rsp and since
rbp i 8-byte, rsp jumps from off byte 8 byte to exactly 16-byte aligned.

## Shadow space

Shadow space has to be at least 32 bytes but may be larger if you want.
Shadow space needs to be directly above rsp at the time a window function is called.
This means shadow space has to be located such that: [rsp+0] to [rsp+31]

Your local variables need to be at [rsp+32] - [rsp+ ...] meaning *after*
shadow space!

Side-Note/Remember: rsp needs to be 16-byte aligned at the time of a windows call.

This means that whenever you want to call a windows function, make sure rsp is
16-byte aligned, then subtract shadow space from rsp, for example subtract 32 bytes
from rsp which is the minimum allowed shadow space.

In the following image, the stack is displayed. It is displayed horizontally not
vertically because I find it easier to visualize how structs need to align their
fields when memory is displayed horizontally. Smaller addresses are to the left,
which is the direction in which new stackframes are added, meaning in which the
stack grows when you subtract from rsp. Structures need to be aligned so that
fields further down the struct are added to the right in the horizontal display.

The red area is 32 byte of shadow space right before the windows function is called.
The blue area is local variables area. It can be seen that the red area needs to
be directly at the rsp and the local area is "before" the red area. This means no
local variable is allowed to live between rsp and the shadow space or within the
shadow space because the callee is allowed to write into shadow space destroying
any data!

![stack frames](../res/images/stack_frames.png "Stack Frames")

Here is an example of how to call a windows function:

```
main PROC

    ; save base of current stack frame to restore it later
    ; push another 8 byte to the stack
    ; RSP is 16-bit aligned afterwards
    push rbp

    ; set new base of new stack frame (to current stack pointer)
    mov rbp, rsp

    ; save space on stack for all local variables
    ; this local space is at larger addresses than the shadow space!
    ; the shadow space is at least 32-byte and needs to be at [rsp+0] to [rsp+31]
    ; Then the local stack parameters are from [rsp+32] - [rsp+ ...]
    sub rsp, 80     ; 80 is multiple of 16. rsp is now 16-bit aligned

    ; Allocate 32 bytes of shadow space
    sub rsp, 32

    ; windows function
    xor rcx, rcx
    mov ecx, 0
    call GetModuleHandleW

    ; remove shadow space
    add rsp, 32

    ; you can use local variables in the area "after the shadow space"
    ; to access the local-stackframe are, use rbp to read the address

    mov rcx, rbp    ; first put rcx at the beginning
    sub rcx, 80     ; use a negative offset to jump to a local variable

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

    ; epilog - restore stack pointer
    mov rsp, rbp
    pop rbp

    ; pops the return address from the top of the stack into the instruction pointer (EIP/RIP)
    ret
main ENDP

END
```


## Strategy

1. When a function is entered, push rbp which 16-byte aligns rsp indirectly.
Also store the old stack pointer into rbp to mark the start of the stack frame
and also the start of the local-area in the local stack frame. That way, you
can access all local variables using rbp and a negative offset.

```
push rbp
mov rbp, rsp
```

2. Subtract the local-area for your local variables. The local-area should
be a multiple of 16 byte so that rsp remains 16-byte aligned.

```
sub rsp, 80
```

Now rbp marks the start of the local area and rsp sits "before" the local area.

By "before" we mean larger addresses since the stack grows toward zero, meaning
closer to zero.

3. Wrap every function call to a windows function in a shadow area.
Subtract shadow space from rsp, make the call, add shadow space back to rsp aftewards.

```
sub rsp, 32 ; add shadow space

call RegisterClassExW
mov dword ptr [rbp-120], eax

add rsp, 32 ; remove shadow space
```