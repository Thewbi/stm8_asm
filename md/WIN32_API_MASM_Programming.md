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

## Visual Studio (Sub)System

In the linker settings, it is possible to select the system.
I am not sure what the system setting really affects.

It has to be tested if windows function calls work if the system
is set to *console* instead of *windows*.

## Shadow space / home space

How does the compiler know whether to add shadow space or not?
The compiler adds shadow space based on the ABI it compiles for.

The following is speculation:

When you look at the declarations of windows functions, you see the
WINAPI keyword:

```
WINUSERAPI
ATOM
WINAPI
RegisterClassA(
    _In_ CONST WNDCLASSA *lpWndClass);
WINUSERAPI
ATOM
WINAPI
RegisterClassW(
    _In_ CONST WNDCLASSW *lpWndClass);
#ifdef UNICODE
#define RegisterClass  RegisterClassW
#else
#define RegisterClass  RegisterClassA
#endif // !UNICODE
```
When the compiler detects WINAPI, it knows the function uses the windows ABI
and it will generate shadow space.

This means you need to either parse the windows headers in your compiler or
you need some other feature to tell the compiler to enter windows ABI and
generate shadow space.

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
be directly at the rsp and the local area is "after" the red area. This means no
local variable is allowed to live between rsp and the shadow space or within the
shadow space because the callee is allowed to write into shadow space destroying
any data!

![stack frames](../res/images/stack_frames_nano_banana.jpg "Stack Frames")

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


## Parameters

Some windows functions (the ones with the W suffix) use wide character string parameters.
Wide characters means that a character is not encoded with a single ASCII byte but
a character is using 2 bytes, hence it is called a wide-character.

An example is the user-defined classname parameter for RegisterClassExW.
In order to encode the classe name wide character string a define in the .data
section might be used:

```
   .data
_9871082405409145994 DB 'GLSample', 00h
; UTF-16LE Unicode string ("MyClass" + null terminator)
szClassName dw 'M','y','C','l','a','s','s', 0
```

Note that in the example above, the szClassName is using dw for wide-characters.
dw is defined word. A word is a two byte (short) data type. (dword is double word = 4 byte = 32 bit).
(qword is quad-word = 8 Byte = 64 bit).

Then there is another define place before szClassName. This define is (wierdly) called _9871082405409145994.

_9871082405409145994 is using defined byte (db or DB). This means that the existence of _9871082405409145994 affects the position of szClassName in memory since they are packed after each other. This means based on the length of _9871082405409145994 (here 9 characters including the null termination) szClassName might be 16-byte aligned or it might not be! In the example above it is not!

This circumstance of szClassName not being 16 byte aligned makes your call to RegisterClassExW() fail!

RegisterClassExW() as many WINAPI windows function calls need to have their wide-character data
16-byte aligned! Otherwise they will crash!

Here is what the AI has to say:

``` AI
In x86-64 MASM, data directives are packed tightly without automatic padding unless requested.
• _9871082405409145994 ('GLSample', 00h) is 9 bytes long (an odd number).
• Because szClassName is declared immediately after it without alignment, szClassName is placed at an odd memory address (e.g., 0x...0009).
• Windows W (Unicode/UTF-16) API functions require wchar_t* strings (LPCWSTR) to be 2-byte aligned (even addresses). When lpszClassName points to an unaligned odd address, RegisterClassExW fails with ERROR_NOACCESS (998) or ERROR_INVALID_PARAMETER (87) and returns 0.
• When you add/remove a character from _9871082405409145994 or delete it, szClassName shifts back to an even memory address, allowing the call to succeed.
Fix: Add ALIGN 2 (or ALIGN 4) before dw declarations in your .data section:
```

The fix is to add ALIGN 2 before any declaration that uses dw!

```
    .data

_9871082405409145994 DB 'GLSample', 00h

align 2

; UTF-16LE Unicode string ("MyClass" + null terminator)
szClassName dw 'M','y','C','l','a','s','s', 0
```

Mind you, adding the align 2 to above _9871082405409145994 will not work.
The reason is that _9871082405409145994 will then be 2 byte aligned but since it
has an odd length of 9, it will still break the alignment of szClassName.
The only option is to add align 2 before every variable!

```
    .data
align 2
_9871082405409145994 DB 'GLSample', 00h

; UTF-16LE Unicode string ("MyClass" + null terminator)
align 2
szClassName dw 'M','y','C','l','a','s','s', 0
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

## Return Value

https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-180

### Returning Structures

https://learn.microsoft.com/en-us/cpp/build/x64-calling-convention?view=msvc-180#return-values

User-defined types can be returned by value from global functions and static member functions. To return a user-defined type by value in RAX, it must have a length of 1, 2, 4, 8, 16, 32, or 64 bits.

Otherwise, the caller must allocate memory for the return value and pass a pointer to it as the first argument. The remaining arguments are then shifted one argument to the right. The same pointer must be returned by the callee in RAX.

Example 3 - returned struct fits into RAX entirely and is returned via RAX.

```
struct Struct2 {
   int j, k;    // Struct2 fits in 64 bits, and meets requirements for return by value.
};
Struct2 func4(int a, double b, int c, float d);
// Caller passes a in RCX, b in XMM1, c in R8, and d in XMM3;
// callee returns Struct2 result by value in RAX.
```

Example 4 - returned struct does not fit into RAX entirely and is returned
allocated memory passed in via RCX. The pointer to the allocated memory has
also have to be returned via RAX although it has been passed in via RCX.

```
struct Struct1 {
   int j, k, l;    // Struct1 exceeds 64 bits.
};

Struct1 func3(int a, double b, int c, float d);

// Caller allocates memory for Struct1 returned and passes pointer in RCX,
// a in RDX, b in XMM2, c in R9, d passed on the stack;
// callee returns pointer to Struct1 result in RAX.
```


