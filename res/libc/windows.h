#ifndef WIN_H_
#define WIN_H_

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
// 64-bit
#define HMODULE unsigned long
// 32-bit
//#define HMODULE int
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
    UINT        cbSize;         // 4 Byte for 64 bit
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
long RegisterClassExW(WNDCLASSEXW *lpWndClass);

//LRESULT DefWindowProcW(
//  [in] HWND   hWnd,
//  [in] UINT   Msg,
//  [in] WPARAM wParam,
//  [in] LPARAM lParam
//);
LRESULT DefWindowProcW(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam);

#endif