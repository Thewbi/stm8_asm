// res\C\samples\opengl\register_class.c

#include <stddef.h>

// https://learn.microsoft.com/en-us/windows/win32/winmsg/window-class-styles
#define CS_OWNDC 0x0020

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

/**/
void RegisterClass(WNDCLASSW *lpWndClass);

int main() {
    //print_string("test");

    int hInstance = GetModuleHandleW(0);

    WNDCLASSW wc;
    wc.style = CS_OWNDC;
    //wc.lpfnWndProc = WndProc;
    wc.cbClsExtra = 0;
    wc.cbWndExtra = 0;
    wc.hInstance = hInstance;
    //wc.hIcon = LoadIcon(NULL, IDI_APPLICATION);
    //wc.hCursor = LoadCursor(NULL, IDC_ARROW);
    //wc.hbrBackground = (HBRUSH) GetStockObject(BLACK_BRUSH);
    wc.lpszMenuName = NULL;
    //wc.lpszClassName = L"GLSample";
    wc.lpszClassName = "GLSample";

    RegisterClass(&wc);

    return 0;
}


/*
int main() {
    return 0;
}
*/
