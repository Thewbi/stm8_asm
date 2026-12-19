// res\C\samples\opengl\create_window_1.c

#include <windows.h>

LRESULT WndProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam) {
    switch (uMsg) {
    //case WM_PAINT: {
    //    PAINTSTRUCT ps;
    //    HDC hdc = BeginPaint(hwnd, &ps);
    //    // Hier zeichnen
    //    EndPaint(hwnd, &ps);
    //    return 0;
    //}
    case WM_DESTROY:
        PostQuitMessage(0);
        return 0;
    default:
        return DefWindowProcW(hwnd, uMsg, wParam, lParam);
    }
    //return DefWindowProcW(hwnd, uMsg, wParam, lParam);
}

// in order to compile this application in MSVC using main() instead of WinMain(),
// set Project Properties : Configuration Properties : Linker : System : SubSystem to Console ( SUBSYSTEM : CONSOLE)
int main() {

    // int WINAPI WinMain(HINSTANCE hInstance,
    //     HINSTANCE hPrevInstance,
    //     LPSTR pCmdLine,
    //     int nCmdShow) {
    HMODULE hInstanceModule = GetModuleHandleW(0);

    WNDCLASSEXW window_class;
    window_class.cbSize = 0x50;                     // 4 byte (+0)
    window_class.style = 3;                         // 4 byte (+4)
    window_class.lpfnWndProc = WndProc;          // 8 byte (+8)
    //window_class.lpfnWndProc = DefWindowProcW;
    window_class.cbClsExtra = 0;                    // 4 byte (32-Bit: +12, 64-Bit: +16)
    window_class.cbWndExtra = 0;                    // 4 byte (32-Bit: +16)
    //window_class.hInstance = hInstance;            // 8 byte (32-Bit: +24)
    window_class.hInstance = hInstanceModule;
    window_class.hIcon = 0;                         // 8 byte (32-Bit: +32)
    window_class.hCursor = 0;                       // 8 byte (32-Bit: +40)
    // window_class.hbrBackground = COLOR_HOTLIGHT; // 8 byte (32-Bit: +48)
    window_class.hbrBackground = 27;
    // window_class.lpszMenuName = NULL;            // 8 byte (32-Bit: +56)
    window_class.lpszMenuName = 0;
    //window_class.lpszClassName = L"GLSample";     // 8 byte (32-Bit: +64)
    window_class.lpszClassName = "L(GLSample)";
    window_class.hIconSm = 0;                       // 8 byte (32-Bit: +72)

    long register_class_result = RegisterClassExW(&window_class);

    HWND hwnd = CreateWindowExW(
        0,                                  // #0  - [register ecx] - Optional window styles.

        // L"GLSample",                     // #1  - [register rdx] - Window class
        "L(GLSample)",

        //L"Learn to Program Windows",      // #2  - [register  r8] - Window text
        "L(Learn to Program Windows)",

        //WS_OVERLAPPEDWINDOW,              // #3  - [register r9d] - Window style, the parser fails to compile the ORed options
        //WS_VISIBLE,
        0x00CF0000,

        CW_USEDEFAULT,                      // #4  - [stack,push 8th] - Size and position
        CW_USEDEFAULT,                      // #5  - [stack,push 7th] - Size and position
        CW_USEDEFAULT,                      // #6  - [stack,push 6th] - Size and position
        CW_USEDEFAULT,                      // #7  - [stack,push 5th] - Size and position

        NULL,                               // #8  - [stack,push 4th] - Parent window

        NULL,                               // #9  - [stack,push 3rd] - Menu

        //hInstance,                        // #10 - [stack,push 2nd] - Instance handle
        hInstanceModule,

        NULL                                // #11 - [stack,push 1st] - Additional application data
    );

    ShowWindow(hwnd, SW_SHOWNORMAL);

    MSG msg;
    while (GetMessageW(&msg, NULL, 0, 0)) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }

    return 0;
}