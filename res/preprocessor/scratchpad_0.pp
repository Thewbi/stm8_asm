// res\C\samples\opengl\get_message_0.c

#include <windows.h>

struct tagtest {
    int a;
};

typedef struct tagtest test;

int func_1(test* param_1) {
    return 0;
}

int main() {

    test t;

    func_1(&t);

    MSG msg;
    int a;
    //GetMessageW(&msg, 0, 0, 0); // Does not work

    cannot apply the & operator to TYPE token!
    test is a variable of a typedeffed type!
    They cause parser invalid state!

    GetMessageW(&test, 0, 0, 0); // Does not work

    //GetMessageW(a, 0, 0, 0); // ok
    //GetMessageW(&a, 0, 0, 0); // ok

    return 0;
}