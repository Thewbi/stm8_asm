#ifndef WIN_H_
#define WIN_H_

#define NULL 0
#define BOOL int
#define LONG long

// just for convenience. Not used by the compiler
#define _Out_
#define _In_opt_
#define _In_
#define _In_

// https://learn.microsoft.com/en-us/windows/win32/winmsg/window-class-styles
#define CS_OWNDC 0x0020

// https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-showwindow

// Hides the window and activates another window.
#define SW_HIDE 0
// Activates and displays a window.
// If the window is minimized, maximized, or arranged,
// the system restores it to its original size and position.
// An application should specify this flag when displaying the window for the first time.
#define SW_SHOWNORMAL 1
#define SW_NORMAL 1
// Activates the window and displays it as a minimized window.
#define SW_SHOWMINIMIZED 2
// Activates the window and displays it as a maximized window.
#define SW_SHOWMAXIMIZED 3
#define SW_MAXIMIZE 3
// Displays a window in its most recent size and position. This value is similar to SW_SHOWNORMAL, except that the window is not activated.
#define SW_SHOWNOACTIVATE 4
// Activates the window and displays it in its current size and position.
#define SW_SHOW 5
// Minimizes the specified window and activates the next top-level window in the Z order.
#define SW_MINIMIZE 6
// Displays the window as a minimized window. This value is similar to SW_SHOWMINIMIZED, except the window is not activated.
#define SW_SHOWMINNOACTIVE 7
// Displays the window in its current size and position. This value is similar to SW_SHOW, except that the window is not activated.
#define SW_SHOWNA 8
// Activates and displays the window. If the window is minimized, maximized, or arranged, the system restores it to its original size and position. An application should specify this flag when restoring a minimized window.
#define SW_RESTORE 9
// Sets the show state based on the SW_ value specified in the STARTUPINFO structure passed to the CreateProcess function by the program that started the application.
#define SW_SHOWDEFAULT 10
// Minimizes a window, even if the thread that owns the window is not responding. This flag should only be used when minimizing windows from a different thread.
#define SW_FORCEMINIMIZE 11

//#define CW_USEDEFAULT       ((int)0x80000000)
#define CW_USEDEFAULT 0x80000000

// https://learn.microsoft.com/en-us/windows/win32/winmsg/window-styles

// The window has a thin-line border
#define WS_BORDER 0x00800000
// The window has a title bar (includes the WS_BORDER style).
#define WS_CAPTION 0x00C00000
// The window is a child window. A window with this style cannot have a menu bar. This style cannot be used with the WS_POPUP style.
#define WS_CHILD 0x40000000
// Same as the WS_CHILD style.
#define WS_CHILDWINDOW 0x40000000
// Excludes the area occupied by child windows when drawing occurs within the parent window. This style is used when creating the parent window.
#define WS_CLIPCHILDREN 0x02000000
// Clips child windows relative to each other; that is, when a particular child window receives a WM_PAINT message, the WS_CLIPSIBLINGS style clips all other overlapping child windows out of the region of the child window to be updated. If WS_CLIPSIBLINGS is not specified and child windows overlap, it is possible, when drawing within the client area of a child window, to draw within the client area of a neighboring child window.
#define WS_CLIPSIBLINGS 0x04000000
// The window is initially disabled. A disabled window cannot receive input from the user. To change this after a window has been created, use the EnableWindow function.
#define WS_DISABLED 0x08000000
// The window has a border of a style typically used with dialog boxes. A window with this style cannot have a title bar.
#define WS_DLGFRAME 0x00400000
// The window is the first control of a group of controls. The group consists of this first control and all controls defined after it, up to the next control with the WS_GROUP style. The first control in each group usually has the WS_TABSTOP style so that the user can move from group to group. The user can subsequently change the keyboard focus from one control in the group to the next control in the group by using the direction keys. You can turn this style on and off to change dialog box navigation. To change this style after a window has been created, use the SetWindowLong function.
#define WS_GROUP 0x00020000
// The window has a horizontal scroll bar.
#define WS_HSCROLL 0x00100000
// The window is initially minimized. Same as the WS_MINIMIZE style.
#define WS_ICONIC 0x20000000
// The window is initially maximized.
#define WS_MAXIMIZE 0x01000000
// The window has a maximize button. Cannot be combined with the WS_EX_CONTEXTHELP style. The WS_SYSMENU style must also be specified.
#define WS_MAXIMIZEBOX 0x00010000
// The window is initially minimized. Same as the WS_ICONIC style.
#define WS_MINIMIZE 0x20000000
// The window has a minimize button. Cannot be combined with the WS_EX_CONTEXTHELP style. The WS_SYSMENU style must also be specified.
#define WS_MINIMIZEBOX 0x00020000
// The window is an overlapped window. An overlapped window has a title bar and a border. Same as the WS_TILED style.
#define WS_OVERLAPPED 0x00000000
// The window is an overlapped window. Same as the WS_TILEDWINDOW style.
#define WS_OVERLAPPEDWINDOW (WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX)
// The window is a pop-up window. This style cannot be used with the WS_CHILD style.
#define WS_POPUP 0x80000000
// The window is a pop-up window. The WS_CAPTION and WS_POPUPWINDOW styles must be combined to make the window menu visible.
#define WS_POPUPWINDOW (WS_POPUP | WS_BORDER | WS_SYSMENU)
// The window has a sizing border. Same as the WS_THICKFRAME style.
#define WS_SIZEBOX 0x00040000
// The window has a window menu on its title bar. The WS_CAPTION style must also be specified.
#define WS_SYSMENU 0x00080000
// The window is a control that can receive the keyboard focus when the user presses the TAB key. Pressing the TAB key changes the keyboard focus to the next control with the WS_TABSTOP style. You can turn this style on and off to change dialog box navigation. To change this style after a window has been created, use the SetWindowLong function. For user-created windows and modeless dialogs to work with tab stops, alter the message loop to call the IsDialogMessage function.
#define WS_TABSTOP 0x00010000
// The window has a sizing border. Same as the WS_SIZEBOX style.
#define WS_THICKFRAME 0x00040000
// The window is an overlapped window. An overlapped window has a title bar and a border. Same as the WS_OVERLAPPED style.
#define WS_TILED 0x00000000
// The window is an overlapped window. Same as the WS_OVERLAPPEDWINDOW style.
#define WS_TILEDWINDOW (WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX)
// The window is initially visible. This style can be turned on and off by using the ShowWindow or SetWindowPos function.
#define WS_VISIBLE 0x10000000
// The window has a vertical scroll bar.
#define WS_VSCROLL 0x00200000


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
#define HMENU unsigned long
//#define LPCWSTR void*
#define LPCWSTR char*
#define DWORD int

// https://learn.microsoft.com/de-de/windows/win32/winprog/windows-data-types
//typedef void* LPVOID; // fix this, the parser fails to correctly process this
#define LPVOID void*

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
    HICON       hIconSm;        // 8 Byte
};

// typedef <oldname> <newname>
typedef struct tagWNDCLASSEXW WNDCLASSEXW;

struct tagPOINT {
    LONG  x;
    LONG  y;
}; // POINT, *PPOINT, NEAR *NPPOINT, FAR *LPPOINT;

typedef struct tagPOINT POINT;

// Message structure
struct tagMSG {
    HWND        hwnd;
    UINT        message;
    WPARAM      wParam;
    LPARAM      lParam;
    DWORD       time;
    //POINT       pt;
#ifdef _MAC
    DWORD       lPrivate;
#endif
}; // MSG, *PMSG, NEAR *NPMSG, FAR *LPMSG;

typedef struct tagMSG MSG;

#define LPMSG *MSG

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

// https://learn.microsoft.com/de-de/windows/win32/api/winuser/nf-winuser-createwindowexw
//
// HWND CreateWindowExW(
//   [in]           DWORD     dwExStyle,
//   [in, optional] LPCWSTR   lpClassName,
//   [in, optional] LPCWSTR   lpWindowName,
//   [in]           DWORD     dwStyle,
//   [in]           int       X,
//   [in]           int       Y,
//   [in]           int       nWidth,
//   [in]           int       nHeight,
//   [in, optional] HWND      hWndParent,
//   [in, optional] HMENU     hMenu,
//   [in, optional] HINSTANCE hInstance,
//   [in, optional] LPVOID    lpParam
// );
HWND CreateWindowExW(
    DWORD     dwExStyle,
    LPCWSTR   lpClassName,
    LPCWSTR   lpWindowName,
    DWORD     dwStyle,
    int       X,
    int       Y,
    int       nWidth,
    int       nHeight,
    HWND      hWndParent,
    HMENU     hMenu,
    HINSTANCE hInstance,
    LPVOID    lpParam
);

//BOOL ShowWindow(
//  [in] HWND hWnd,
//  [in] int  nCmdShow
//);
BOOL ShowWindow(
  HWND hWnd,
  int nCmdShow
);

BOOL GetMessageW(
    struct tagMSG* lpMsg,
    HWND hWnd,
    UINT wMsgFilterMin,
    UINT wMsgFilterMax
);

#endif