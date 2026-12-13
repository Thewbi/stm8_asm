// res\C\samples\opengl\struct_17.c

#include <windows.h>

struct tagtest {
    int a;
};

typedef struct tagtest test;

int func_1(test* param_1) {
    return 0;
}

typedef int blul;

int main() {

    test t;
    blul b;

    func_1(&t);

    MSG msg_a;
    MSG msg;
    int a;
    GetMessageW(&msg, 0, 0, 0); // Does not work
    //GetMessageW(&t, 0, 0, 0); // Does not work

    // The problem is that currently the type system
    // case-sensitive. Every type is converted to
    // lowercase. This means that after type-deffing MSG,
    // the variable msg is misinterpreted for the type
    // MSG and taking the address of a type is illegal!
    //
    // Solution make variables and types case-sensitive.
    // That way MSG is a type and msg is a variable
    // and the code will be correct!

    //GetMessageW(&msg_a, 0, 0, 0); // ok
    //GetMessageW(&b, 0, 0, 0); // ok
    //GetMessageW(a, 0, 0, 0); // ok
    //GetMessageW(&a, 0, 0, 0); // ok

    return 0;
}
