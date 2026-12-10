// res\C\samples\opengl\load_icon_0.c

#include <stddef.h>

// https://learn.microsoft.com/en-us/windows/win32/winmsg/window-class-styles
#define CS_OWNDC 0x0020

#define MAKEINTRESOURCE(a) a
#define IDI_APPLICATION     MAKEINTRESOURCE(32512)
#define IDI_HAND            MAKEINTRESOURCE(32513)
#define IDI_QUESTION        MAKEINTRESOURCE(32514)
#define IDI_EXCLAMATION     MAKEINTRESOURCE(32515)
#define IDI_ASTERISK        MAKEINTRESOURCE(32516)

#define UINT unsigned int
#define WNDPROC void*
#define HINSTANCE unsigned long
#define HICON unsigned long
#define HCURSOR unsigned long
#define HBRUSH unsigned long
#define LPCWSTR char*

// HICON LoadIconW(
//   [in, optional] HINSTANCE hInstance,
//   [in]           LPCWSTR   lpIconName
// );

HICON LoadIconW(HINSTANCE hInstance, UINT lpIconName);

int main() {
    HICON result = LoadIconW(0, IDI_APPLICATION);

    return 0;
}

/*
int main() {
    return 0;
}
*/
