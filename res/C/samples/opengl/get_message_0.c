// res\C\samples\opengl\get_message_0.c

#include <windows.h>

int main() {

    MSG msg;
    GetMessageW(&msg, 0, 0, 0);

    return 0;
}