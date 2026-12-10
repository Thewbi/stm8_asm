// res\C\samples\opengl\register_class_0.c

#include <stddef.h>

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
#define HICON unsigned long
#define HCURSOR unsigned long
#define HBRUSH unsigned long
//#define LPCWSTR void*
#define LPCWSTR char*

//WNDCLASSEXW STRUCT     ; (https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-wndclassexw)
//  cbSize          DWORD   ?
//  style           DWORD   ?
//  lpfnWndProc     QWORD   ?
//  cbClsExtra      DWORD   ?
//  cbWndExtra      DWORD   ?
//  hInstance       QWORD   ?
//  hIcon           QWORD   ?
//  hCursor         QWORD   ?
//  hbrBackground   QWORD   ?
//  lpszMenuName    QWORD   ?
//  lpszClassName   QWORD   ?
//  hIconSm         QWORD   ?
//WNDCLASSEXW ENDS

//typedef struct tagWNDCLASSW {
//    UINT        style;
//    //WNDPROC     lpfnWndProc;
//    //int         cbClsExtra;
//    //int         cbWndExtra;
//    //HINSTANCE   hInstance;
//    //HICON       hIcon;
//    //HCURSOR     hCursor;
//    //HBRUSH      hbrBackground;
//    //LPCWSTR     lpszMenuName;
//    //LPCWSTR     lpszClassName;
//} WNDCLASSW;

struct tagWNDCLASSW {
    //UINT        cbSize;
    UINT        style;
    WNDPROC     lpfnWndProc;
    int         cbClsExtra;
    int         cbWndExtra;
    HINSTANCE   hInstance;
    HICON       hIcon;
    HCURSOR     hCursor;
    HBRUSH      hbrBackground;
    LPCWSTR     lpszMenuName;
    LPCWSTR     lpszClassName;
};

// typedef <oldname> <newname>
typedef struct tagWNDCLASSW WNDCLASSW;

// HMODULE GetModuleHandleW(
//   [in, optional] LPCWSTR lpModuleName
// );
int GetModuleHandleW(char* lpModuleName);

// HICON LoadIconW(
//   [in, optional] HINSTANCE hInstance,
//   [in]           LPCWSTR   lpIconName
// );

HICON LoadIconW(HINSTANCE hInstance, UINT lpIconName);

// HCURSOR LoadCursorW(
//   [in, optional] HINSTANCE hInstance,
//   [in]           LPCWSTR   lpCursorName
// );

HCURSOR LoadCursorW(HINSTANCE hInstance, UINT lpCursorName);

long RegisterClassW(WNDCLASSW *lpWndClass);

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

int main() {
    //print_string("test");

/*
    __asm {
        ; Window procedure
        WinProc PROC hWin:QWORD, uMsg:DWORD, wParam:QWORD, lParam:QWORD

            ; hWin in RCX
            ; uMsg in EDX
            ; wParam in R8
            ; lParam in R9

            ; Check the message uMsg (is in edx)
            cmp     edx, WM_CREATE
            je      handleCreateMsg
            cmp     edx, WM_PAINT
            je      handlePaintMsg
            cmp     edx, WM_DESTROY
            je      handleDestroyMsg
            cmp     edx, WM_SIZE
            je      handleResizeMsg

            ; default handler   (called with input params hWin,uMsg,wParam and lParam still in registers rcx,edx,r8 and r9)
            sub     rsp, 20h
            call    DefWindowProcW    ; (https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-defwindowprocw)
            add     rsp, 20h
            ret

        handleCreateMsg:
            xor     rax, rax
            ret

        handlePaintMsg:
            xor     rax, rax
            ret

        handleDestroyMsg:    ;(https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-postquitmessage)
            sub     rsp, 20h
            mov     rcx, 0          ; exit with exitcode 0
            call    PostQuitMessage
            add     rsp, 20h
            xor     rax, rax
            ret

        handleResizeMsg:
            xor     rax, rax
            ret

        WinProc ENDP
    }
*/

    int hInstance = GetModuleHandleW(0);

    WNDCLASSW wc;
    //wc.cbSize = 0x50;
    wc.style = CS_OWNDC;
    //wc.lpfnWndProc = WndProc;
    wc.cbClsExtra = 0;
    wc.cbWndExtra = 0;
    wc.hInstance = &hInstance;
    wc.hIcon = LoadIconW(NULL, IDI_APPLICATION);
    wc.hCursor = LoadCursorW(NULL, IDC_ARROW);
    wc.hbrBackground = COLOR_HOTLIGHT;
    wc.lpszMenuName = NULL;
    //wc.lpszClassName = L"GLSample";
    wc.lpszClassName = "GLSample";

    long register_class_result = RegisterClassW(&wc);

    return register_class_result;
}


/*
int main() {
    return 0;
}
*/

/*

LRESULT CALLBACK WndProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam) {
    switch (uMsg) {
    case WM_PAINT: {
        PAINTSTRUCT ps;
        HDC hdc = BeginPaint(hwnd, &ps);
        // Hier zeichnen
        EndPaint(hwnd, &ps);
        return 0;
    }
    case WM_DESTROY:
        PostQuitMessage(0);
        return 0;
    default:
        return DefWindowProcW(hwnd, uMsg, wParam, lParam);
    }
}

int main() {
    //print_string("test");

    int hInstance = GetModuleHandleW(0);

    WNDCLASSW wc;
    wc.style = CS_OWNDC;
    wc.lpfnWndProc = WndProc;
    wc.cbClsExtra = 0;
    wc.cbWndExtra = 0;
    wc.hInstance = &hInstance;
    wc.hIcon = LoadIconW(NULL, IDI_APPLICATION);
    wc.hCursor = LoadCursor(NULL, IDC_ARROW);
    wc.hbrBackground = (HBRUSH) GetStockObject(BLACK_BRUSH);
    wc.lpszMenuName = NULL;
    //wc.lpszClassName = L"GLSample";
    wc.lpszClassName = L"GLSample";

    WORD result = RegisterClass(&wc);

    return result;
}
*/