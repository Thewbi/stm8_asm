// res\C\samples\opengl\get_message_1.c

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
    //GetMessageW(&msg, 0, 0, 0);



    GetMessageW(&test, 0, 0, 0);

    return 0;
}