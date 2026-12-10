// res\C\samples\opengl\register_class_2.c

#include <stddef.h>

/*
int putchar(int c);

int print_string(char* s)
{
    int len = 0;
    int val = 0;
    do {
        val = *s;           // retrieve current char
        s = s + 1;          // increment pointer for next loop
        if (val != 0) {     // increment string length
            int result = putchar(val);
            len++;
        }
    } while (val != 0);

    return 0;
}
*/

// https://learn.microsoft.com/en-us/windows/win32/winmsg/window-class-styles
#define CS_OWNDC 0x0020

#define MAKEINTRESOURCE(a) a

#define IDI_APPLICATION     MAKEINTRESOURCE(32512)
#define IDI_HAND            MAKEINTRESOURCE(32513)
#define IDI_QUESTION        MAKEINTRESOURCE(32514)
#define IDI_EXCLAMATION     MAKEINTRESOURCE(32515)
#define IDI_ASTERISK        MAKEINTRESOURCE(32516)

#define IDC_ARROW           MAKEINTRESOURCE(32512)

#define COLOR_HOTLIGHT      26

// Window messages
#define WM_CREATE           1
#define WM_DESTROY          2
#define WM_SIZE             5
#define WM_PAINT            15

#define LRESULT long
#define HWND long
#define WPARAM long
#define LPARAM long

#define UINT unsigned int
#define WNDPROC void*
#define HINSTANCE unsigned long
//#define HMODULE unsigned long
#define HMODULE int
#define HICON unsigned long
#define HCURSOR unsigned long
#define HBRUSH unsigned long
//#define LPCWSTR void*
#define LPCWSTR char*

////WNDCLASSEXW STRUCT     ; (https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-wndclassexw)
////  cbSize          DWORD   ?
////  style           DWORD   ?
////  lpfnWndProc     QWORD   ?
////  cbClsExtra      DWORD   ?
////  cbWndExtra      DWORD   ?
////  hInstance       QWORD   ?
////  hIcon           QWORD   ?
////  hCursor         QWORD   ?
////  hbrBackground   QWORD   ?
////  lpszMenuName    QWORD   ?
////  lpszClassName   QWORD   ?
////  hIconSm         QWORD   ?
////WNDCLASSEXW ENDS
//
////typedef struct tagWNDCLASSW {
////    UINT        style;
////    //WNDPROC     lpfnWndProc;
////    //int         cbClsExtra;
////    //int         cbWndExtra;
////    //HINSTANCE   hInstance;
////    //HICON       hIcon;
////    //HCURSOR     hCursor;
////    //HBRUSH      hbrBackground;
////    //LPCWSTR     lpszMenuName;
////    //LPCWSTR     lpszClassName;
////} WNDCLASSW;
//
///*
//struct tagWNDCLASSW {
//    //UINT        cbSize;
//    UINT        style;          // 4 Byte
//    WNDPROC     lpfnWndProc;    // 8 Byte
//    int         cbClsExtra;     // 4 Byte
//    int         cbWndExtra;     // 4 Byte
//    HINSTANCE   hInstance;      // 8 Byte
//    HICON       hIcon;          // 8 Byte
//    HCURSOR     hCursor;        // 8 Byte
//    HBRUSH      hbrBackground;  // 8 Byte
//    LPCWSTR     lpszMenuName;   // 8 Byte
//    LPCWSTR     lpszClassName;  // 8 Byte
//};
//*/
//
//// typedef <oldname> <newname>
////typedef struct tagWNDCLASSW WNDCLASSW;
//
// 80 bytes
struct tagWNDCLASSEXW {
    UINT        cbSize;         // 4 Byte
    UINT        style;          // 4 Byte
    WNDPROC     lpfnWndProc;    // 8 Byte
    int         cbClsExtra;     // 4 Byte
    int         cbWndExtra;     // 4 Byte
    HINSTANCE   hInstance;      // 8 Byte
    HICON       hIcon;          // 8 Byte
    HCURSOR     hCursor;        // 8 Byte
    HBRUSH      hbrBackground;  // 8 Byte
    LPCWSTR     lpszMenuName;   // 8 Byte
    LPCWSTR     lpszClassName;  // 8 Byte
    HICON       hIconSmall;     // 8 Byte
};

// typedef <oldname> <newname>
typedef struct tagWNDCLASSEXW WNDCLASSEXW;

// HMODULE GetModuleHandleW(
//   [in, optional] LPCWSTR lpModuleName
// );
HMODULE GetModuleHandleW(char* lpModuleName);

//// HICON LoadIconW(
////   [in, optional] HINSTANCE hInstance,
////   [in]           LPCWSTR   lpIconName
//// );
//HICON LoadIconW(HINSTANCE hInstance, UINT lpIconName);
//
//// HCURSOR LoadCursorW(
////   [in, optional] HINSTANCE hInstance,
////   [in]           LPCWSTR   lpCursorName
//// );
//HCURSOR LoadCursorW(HINSTANCE hInstance, UINT lpCursorName);
//
//// ATOM RegisterClassW(
////   [in] const WNDCLASSW *lpWndClass
//// );
//// Return Wenn die Funktion fehlschlaegt, ist der Rueckgabewert null.
//// Rufen Sie GetLastError auf, um erweiterte Fehlerinformationen zu erhalten.
////long RegisterClassW(WNDCLASSW *lpWndClass);
int RegisterClassExW(WNDCLASSEXW *lpWndClass);

//LRESULT DefWindowProcW(
//  [in] HWND   hWnd,
//  [in] UINT   Msg,
//  [in] WPARAM wParam,
//  [in] LPARAM lParam
//);
LRESULT DefWindowProcW(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam);

//LRESULT CALLBACK WndProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam) {
LRESULT WndProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam) {
    //switch (uMsg) {
    //case WM_PAINT: {
    //    PAINTSTRUCT ps;
    //    HDC hdc = BeginPaint(hwnd, &ps);
    //    // Hier zeichnen
    //    EndPaint(hwnd, &ps);
    //    return 0;
    //}
    //case WM_DESTROY:
    //    PostQuitMessage(0);
    //    return 0;
    //default:
    //    return DefWindowProc(hwnd, uMsg, wParam, lParam);
    //}
    return DefWindowProcW(hwnd, uMsg, wParam, lParam);
}

//int GetLastError();

int main() {
    //print_string("test");

    HMODULE hInstance = GetModuleHandleW(0);
    //if (hInstance == 0) {
    //    print_string("[ERR] GetModuleHandleW() failed!"); putchar(13); putchar(10);
    //    return GetLastError();
    //} else {
    //    print_string("[OK] GetModuleHandleW()"); putchar(13); putchar(10);
    //}

///*
//    HICON h_icon = LoadIconW(NULL, IDI_APPLICATION);
//    if (h_icon == 0) {
//        print_string("[ERR] LoadIconW() failed!"); putchar(13); putchar(10);
//        return GetLastError();
//    } else {
//        print_string("[OK] LoadIconW()"); putchar(13); putchar(10);
//    }
//
//    HICON h_cursor = LoadCursorW(NULL, IDC_ARROW);
//    if (h_cursor == 0) {
//        print_string("[ERR] LoadCursorW() failed!"); putchar(13); putchar(10);
//        return GetLastError();
//    } else {
//        print_string("[OK] LoadCursorW()"); putchar(13); putchar(10);
//    }
//*/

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

    WNDCLASSEXW wc;
    wc.cbSize = 0x50;                   // 4 byte (+0)
    wc.style = 3;                       // 4 byte (+4)
    wc.lpfnWndProc = WndProc;           // 8 byte (+8)
    wc.cbClsExtra = 0;                  // 4 byte (+12)
    wc.cbWndExtra = 0;                  // 4 byte (+16)
    wc.hInstance = &hInstance;          // 8 byte (+24)
    wc.hIcon = 0;                       // 8 byte (+32)
    wc.hCursor = 0;                     // 8 byte (+40)
    wc.hbrBackground = COLOR_HOTLIGHT;  // 8 byte (+48)
    wc.lpszMenuName = NULL;             // 8 byte (+56)
    //wc.lpszClassName = L"GLSample";
    wc.lpszClassName = "GLSample";      // 8 byte (+64)
    wc.hIconSmall = 0;                  // 8 byte (+72)

    long register_class_result = RegisterClassExW(&wc);
//
//    if (register_class_result == 0) {
//        print_string("[ERR] RegisterClassW() failed!"); putchar(13); putchar(10);
//        return GetLastError();
//    } else {
//        print_string("[OK] RegisterClassW()"); putchar(13); putchar(10);
//    }
//
//    return register_class_result;
//    */
//
    return 0;
}