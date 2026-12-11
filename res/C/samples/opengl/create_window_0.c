// res\C\samples\opengl\create_window_0.c

#include <windows.h>

// in order to compile this application in MSVC using main() instead of WinMain(),
// set Project Properties : Configuration Properties : Linker : System : SubSystem to Console ( SUBSYSTEM : CONSOLE)
int main() {
////int WINAPI WinMain(HINSTANCE hInstance,
////    HINSTANCE hPrevInstance,
////    LPSTR pCmdLine,
////    int nCmdShow) {
    HMODULE hInstanceModule = GetModuleHandleW(0);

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
    window_class.style = 3;                         // 4 byte (+4)
    // window_class.lpfnWndProc = WndProc;          // 8 byte (+8)
    window_class.lpfnWndProc = DefWindowProcW;
    window_class.cbClsExtra = 0;                    // 4 byte (32-Bit: +12, 64-Bit: +16)
    window_class.cbWndExtra = 0;                    // 4 byte (32-Bit: +16)
    //window_class.hInstance = hInstance;            // 8 byte (32-Bit: +24)
    window_class.hInstance = hInstanceModule;
    window_class.hIcon = 0;                         // 8 byte (32-Bit: +32)
    window_class.hCursor = 0;                       // 8 byte (32-Bit: +40)
    // window_class.hbrBackground = COLOR_HOTLIGHT; // 8 byte (32-Bit: +48)
    window_class.hbrBackground = 0;
    // window_class.lpszMenuName = NULL;            // 8 byte (32-Bit: +56)
    window_class.lpszMenuName = 0;
    //window_class.lpszClassName = L"GLSample";     // 8 byte (32-Bit: +64)
    window_class.lpszClassName = "L(GLSample)";
    window_class.hIconSm = 0;                       // 8 byte (32-Bit: +72)

    long register_class_result = RegisterClassExW(&window_class);

    HWND hwnd = CreateWindowExW(
        0,                                  // #0 Optional window styles.
        // L"GLSample",                     // #1 Window class
        "L(GLSample)",
        //L"Learn to Program Windows",      // #2 Window text
        "L(Learn to Program Windows)",
        //WS_OVERLAPPEDWINDOW,              // #3 Window style, the parser fails to compile the ORed options
        WS_VISIBLE,
        CW_USEDEFAULT,                      // #4 Size and position
        CW_USEDEFAULT,                      // #5 Size and position
        CW_USEDEFAULT,                      // #6 Size and position
        CW_USEDEFAULT,                      // #7 Size and position
        NULL,                               // #8 Parent window
        NULL,                               // #9 Menu
        //hInstance,                        // #10 Instance handle
        hInstanceModule,
        NULL                                // #11 Additional application data
    );

    ShowWindow(hwnd, SW_SHOWNORMAL);

    MSG msg;
    while (GetMessage(&msg, NULL, 0, 0)) {
        TranslateMessage(&msg);
        DispatchMessage(&msg);
    }

    return 0;
}