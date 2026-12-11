// res\C\samples\opengl\register_class_3.c

#include <windows.h>

int main() {
    HMODULE hInstance = GetModuleHandleW(0);

/*
    struct tagWNDCLASSEXW wc;
    wc.cbSize = 0x50;                   // 4 byte
    wc.style = CS_OWNDC;                // 4 byte
    wc.lpfnWndProc = WndProc;           // 8 byte
    wc.cbClsExtra = 7;                  // 4 byte
    wc.cbWndExtra = 8;                  // 4 byte
    wc.hInstance = &hInstance;          // 8 byte
    wc.hIcon = h_icon;                  // 8 byte
    wc.hCursor = h_cursor;              // 8 byte
    wc.hbrBackground = COLOR_HOTLIGHT;  // 8 byte
    wc.lpszMenuName = NULL;             // 8 byte
    //wc.lpszClassName = L"GLSample";
    wc.lpszClassName = "GLSample";      // 8 byte
    wc.hIconSmall = h_icon;             // 8 byte
*/

    WNDCLASSEXW window_class;

    window_class.cbSize = 0x50;                     // 4 byte (+0)

    //window_class.style = 3;                      // 4 byte (+4)
    window_class.style = 0;

    // window_class.lpfnWndProc = WndProc;          // 8 byte (+8)
    window_class.lpfnWndProc = DefWindowProcW;

    window_class.cbClsExtra = 1;                 // 4 byte (32-Bit: +12, 64-Bit: +16)

    window_class.cbWndExtra = 2;                 // 4 byte (32-Bit: +16)

    window_class.hInstance = hInstance;         // 8 byte (32-Bit: +24)

    window_class.hIcon = 0;                      // 8 byte (32-Bit: +32)

    window_class.hCursor = 0;                    // 8 byte (32-Bit: +40)

    // window_class.hbrBackground = COLOR_HOTLIGHT; // 8 byte (32-Bit: +48)
    window_class.hbrBackground = 0;

    // window_class.lpszMenuName = NULL;            // 8 byte (32-Bit: +56)
    window_class.lpszMenuName = 0;

    // //window_class.lpszClassName = L"GLSample";
    window_class.lpszClassName = "L(GLSample)";     // 8 byte (32-Bit: +64)
    //window_class.lpszClassName = szClassName;

    window_class.hIconSmall = 0;                 // 8 byte (32-Bit: +72)

    long register_class_result = RegisterClassExW(&window_class);

    return 0;
}