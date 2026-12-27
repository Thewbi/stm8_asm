#ifndef WIN_H_
#define WIN_H_

#define NULL 0
#define BOOL int
#define LONG long
#define VOID void

// just for convenience. Not used by the compiler
#define _Out_
#define _In_opt_
#define _In_
#define _In_

//
//  These are the generic rights.
//

#define GENERIC_READ                     (0x80000000L)
#define GENERIC_WRITE                    (0x40000000L)
#define GENERIC_EXECUTE                  (0x20000000L)
#define GENERIC_ALL                      (0x10000000L)

//
// Define access rights to files and directories
//

//
// The FILE_READ_DATA and FILE_WRITE_DATA constants are also defined in
// devioctl.h as FILE_READ_ACCESS and FILE_WRITE_ACCESS. The values for these
// constants *MUST* always be in sync.
// The values are redefined in devioctl.h because they must be available to
// both DOS and NT.
//

//#define FILE_READ_DATA            ( 0x0001 )    // file & pipe
//#define FILE_LIST_DIRECTORY       ( 0x0001 )    // directory
//
//#define FILE_WRITE_DATA           ( 0x0002 )    // file & pipe
//#define FILE_ADD_FILE             ( 0x0002 )    // directory
//
//#define FILE_APPEND_DATA          ( 0x0004 )    // file
//#define FILE_ADD_SUBDIRECTORY     ( 0x0004 )    // directory
//#define FILE_CREATE_PIPE_INSTANCE ( 0x0004 )    // named pipe
//
//
//#define FILE_READ_EA              ( 0x0008 )    // file & directory
//
//#define FILE_WRITE_EA             ( 0x0010 )    // file & directory
//
//#define FILE_EXECUTE              ( 0x0020 )    // file
//#define FILE_TRAVERSE             ( 0x0020 )    // directory
//
//#define FILE_DELETE_CHILD         ( 0x0040 )    // directory
//
//#define FILE_READ_ATTRIBUTES      ( 0x0080 )    // all
//
//#define FILE_WRITE_ATTRIBUTES     ( 0x0100 )    // all
//
//#define FILE_ALL_ACCESS (STANDARD_RIGHTS_REQUIRED | SYNCHRONIZE | 0x1FF)
//
//#define FILE_GENERIC_READ         (STANDARD_RIGHTS_READ     |\
//                                   FILE_READ_DATA           |\
//                                   FILE_READ_ATTRIBUTES     |\
//                                   FILE_READ_EA             |\
//                                   SYNCHRONIZE)
//
//
//#define FILE_GENERIC_WRITE        (STANDARD_RIGHTS_WRITE    |\
//                                   FILE_WRITE_DATA          |\
//                                   FILE_WRITE_ATTRIBUTES    |\
//                                   FILE_WRITE_EA            |\
//                                   FILE_APPEND_DATA         |\
//                                   SYNCHRONIZE)
//
//
//#define FILE_GENERIC_EXECUTE      (STANDARD_RIGHTS_EXECUTE  |\
//                                   FILE_READ_ATTRIBUTES     |\
//                                   FILE_EXECUTE             |\
//                                   SYNCHRONIZE)
//
//#define FILE_SHARE_READ                 0x00000001
//#define FILE_SHARE_WRITE                0x00000002
//#define FILE_SHARE_DELETE               0x00000004
//#define FILE_ATTRIBUTE_READONLY             0x00000001
//#define FILE_ATTRIBUTE_HIDDEN               0x00000002
//#define FILE_ATTRIBUTE_SYSTEM               0x00000004
//#define FILE_ATTRIBUTE_DIRECTORY            0x00000010
//#define FILE_ATTRIBUTE_ARCHIVE              0x00000020
//#define FILE_ATTRIBUTE_DEVICE               0x00000040
#define FILE_ATTRIBUTE_NORMAL               0x00000080
//#define FILE_ATTRIBUTE_TEMPORARY            0x00000100
//#define FILE_ATTRIBUTE_SPARSE_FILE          0x00000200
//#define FILE_ATTRIBUTE_REPARSE_POINT        0x00000400
//#define FILE_ATTRIBUTE_COMPRESSED           0x00000800
//#define FILE_ATTRIBUTE_OFFLINE              0x00001000
//#define FILE_ATTRIBUTE_NOT_CONTENT_INDEXED  0x00002000
//#define FILE_ATTRIBUTE_ENCRYPTED            0x00004000
//#define FILE_ATTRIBUTE_INTEGRITY_STREAM     0x00008000
//#define FILE_ATTRIBUTE_VIRTUAL              0x00010000
//#define FILE_ATTRIBUTE_NO_SCRUB_DATA        0x00020000
//#define FILE_ATTRIBUTE_EA                   0x00040000
//#define FILE_ATTRIBUTE_PINNED               0x00080000
//#define FILE_ATTRIBUTE_UNPINNED             0x00100000
//#define FILE_ATTRIBUTE_RECALL_ON_OPEN       0x00040000
//#define FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS 0x00400000
//#define TREE_CONNECT_ATTRIBUTE_PRIVACY      0x00004000
//#define TREE_CONNECT_ATTRIBUTE_INTEGRITY    0x00008000
//#define TREE_CONNECT_ATTRIBUTE_GLOBAL       0x00000004
//#define TREE_CONNECT_ATTRIBUTE_PINNED       0x00000002
//#define FILE_ATTRIBUTE_STRICTLY_SEQUENTIAL  0x20000000
//#define FILE_NOTIFY_CHANGE_FILE_NAME    0x00000001
//#define FILE_NOTIFY_CHANGE_DIR_NAME     0x00000002
//#define FILE_NOTIFY_CHANGE_ATTRIBUTES   0x00000004
//#define FILE_NOTIFY_CHANGE_SIZE         0x00000008
//#define FILE_NOTIFY_CHANGE_LAST_WRITE   0x00000010
//#define FILE_NOTIFY_CHANGE_LAST_ACCESS  0x00000020
//#define FILE_NOTIFY_CHANGE_CREATION     0x00000040
//#define FILE_NOTIFY_CHANGE_SECURITY     0x00000100
//#define FILE_ACTION_ADDED                   0x00000001
//#define FILE_ACTION_REMOVED                 0x00000002
//#define FILE_ACTION_MODIFIED                0x00000003
//#define FILE_ACTION_RENAMED_OLD_NAME        0x00000004
//#define FILE_ACTION_RENAMED_NEW_NAME        0x00000005
//#define MAILSLOT_NO_MESSAGE             ((DWORD)-1)
//#define MAILSLOT_WAIT_FOREVER           ((DWORD)-1)
//#define FILE_CASE_SENSITIVE_SEARCH          0x00000001
//#define FILE_CASE_PRESERVED_NAMES           0x00000002
//#define FILE_UNICODE_ON_DISK                0x00000004
//#define FILE_PERSISTENT_ACLS                0x00000008
//#define FILE_FILE_COMPRESSION               0x00000010
//#define FILE_VOLUME_QUOTAS                  0x00000020
//#define FILE_SUPPORTS_SPARSE_FILES          0x00000040
//#define FILE_SUPPORTS_REPARSE_POINTS        0x00000080
//#define FILE_SUPPORTS_REMOTE_STORAGE        0x00000100
//#define FILE_RETURNS_CLEANUP_RESULT_INFO    0x00000200
//#define FILE_SUPPORTS_POSIX_UNLINK_RENAME   0x00000400
//#define FILE_SUPPORTS_BYPASS_IO             0x00000800
//#define FILE_SUPPORTS_STREAM_SNAPSHOTS      0x00001000
//#define FILE_SUPPORTS_CASE_SENSITIVE_DIRS   0x00002000
//
//#define FILE_VOLUME_IS_COMPRESSED           0x00008000
//#define FILE_SUPPORTS_OBJECT_IDS            0x00010000
//#define FILE_SUPPORTS_ENCRYPTION            0x00020000
//#define FILE_NAMED_STREAMS                  0x00040000
//#define FILE_READ_ONLY_VOLUME               0x00080000
//#define FILE_SEQUENTIAL_WRITE_ONCE          0x00100000
//#define FILE_SUPPORTS_TRANSACTIONS          0x00200000
//#define FILE_SUPPORTS_HARD_LINKS            0x00400000
//#define FILE_SUPPORTS_EXTENDED_ATTRIBUTES   0x00800000
//#define FILE_SUPPORTS_OPEN_BY_FILE_ID       0x01000000
//#define FILE_SUPPORTS_USN_JOURNAL           0x02000000
//#define FILE_SUPPORTS_INTEGRITY_STREAMS     0x04000000
//#define FILE_SUPPORTS_BLOCK_REFCOUNTING     0x08000000
//#define FILE_SUPPORTS_SPARSE_VDL            0x10000000
//#define FILE_DAX_VOLUME                     0x20000000
//#define FILE_SUPPORTS_GHOSTING              0x40000000
//
////
//// Constants
////
#define CREATE_NEW          1
#define CREATE_ALWAYS       2
#define OPEN_EXISTING       3
#define OPEN_ALWAYS         4
#define TRUNCATE_EXISTING   5
//
//#define INVALID_FILE_SIZE ((DWORD)0xFFFFFFFF)
//#define INVALID_SET_FILE_POINTER ((DWORD)-1)
//#define INVALID_FILE_ATTRIBUTES ((DWORD)-1)

/*
 * PeekMessage() Options
 */
#define PM_NOREMOVE         0x0000
#define PM_REMOVE           0x0001
#define PM_NOYIELD          0x0002

int CreateFileA(char *lpFileName,
    unsigned int dwDesiredAccess,
    int dwShareMode,
    int lpSecurityAttributes,
    int dwCreationDisposition,
    int dwFlagsAndAttributes,
    int hTemplateFile);

int GetLastError();

//
// Win32 API
//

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

#define HDC long
#define HGLRC long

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
typedef unsigned long DWORD;  // 4 byte on win64! long needs to be translated to 4 byte. it is not longlong!
typedef unsigned short WORD;
typedef unsigned char BYTE;

// https://learn.microsoft.com/de-de/windows/win32/winprog/windows-data-types
//typedef void* LPVOID; // fix this, the parser fails to correctly process this
#define LPVOID void*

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
    POINT       pt;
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

// ATOM RegisterClassExW(
//   [in] const WNDCLASSW *lpWndClass
// );
// Return Wenn die Funktion fehlschlaegt, ist der Rueckgabewert null.
// Rufen Sie GetLastError auf, um erweiterte Fehlerinformationen zu erhalten.
long RegisterClassExW(WNDCLASSEXW *lpWndClass);

// https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-unregisterclassas
//
//BOOL UnregisterClassW(
//  [in]           LPCWSTR   lpClassName,
//  [in, optional] HINSTANCE hInstance
//);
BOOL UnregisterClassW(
  LPCWSTR   lpClassName,
  HINSTANCE hInstance
);

// LRESULT DefWindowProcW(
//   [in] HWND   hWnd,
//   [in] UINT   Msg,
//   [in] WPARAM wParam,
//   [in] LPARAM lParam
// );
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
    DWORD     dwExStyle,        // 4 Byte
    LPCWSTR   lpClassName,      // 8 Byte
    LPCWSTR   lpWindowName,     // 8 Byte
    DWORD     dwStyle,          // 4 Byte
    int       X,                // 4 Byte
    int       Y,                // 4 Byte
    int       nWidth,           // 4 Byte
    int       nHeight,          // 4 Byte
    HWND      hWndParent,       // 8 Byte
    HMENU     hMenu,            // 8 Byte
    HINSTANCE hInstance,        // 8 Byte
    LPVOID    lpParam           // 8 Byte
);

// BOOL DestroyWindow(
//   [in] HWND hWnd
// );
BOOL DestroyWindow(
  HWND hWnd
);

// BOOL ShowWindow(
//   [in] HWND hWnd,
//   [in] int  nCmdShow
// );
BOOL ShowWindow(
  HWND hWnd,
  int nCmdShow
);

// BOOL GetMessageW(
//   [out]          LPMSG lpMsg,
//   [in, optional] HWND  hWnd,
//   [in]           UINT  wMsgFilterMin,
//   [in]           UINT  wMsgFilterMax
// );
BOOL GetMessageW(
    struct tagMSG* lpMsg,
    HWND hWnd,
    UINT wMsgFilterMin,
    UINT wMsgFilterMax
);

/**/
//BOOL
//WINAPI
//PeekMessageW(
//    _Out_ LPMSG lpMsg,
//    _In_opt_ HWND hWnd,
//    _In_ UINT wMsgFilterMin,
//    _In_ UINT wMsgFilterMax,
//    _In_ UINT wRemoveMsg);
BOOL PeekMessageW(
    struct tagMSG* lpMsg,
    HWND hWnd,
    UINT wMsgFilterMin,
    UINT wMsgFilterMax,
    UINT wRemoveMsg
);


// BOOL TranslateMessage(
//   [in] const MSG *lpMsg
// );
BOOL TranslateMessage(
   MSG *lpMsg
);

// LRESULT DispatchMessageW(
//   [in] const MSG *lpMsg
// );
LRESULT DispatchMessageW(
  MSG *lpMsg
);

VOID PostQuitMessage(
  int nExitCode
);

HDC GetDC(
    HWND hWnd
);

// https://learn.microsoft.com/de-de/windows/win32/api/winuser/nf-winuser-releasedc
//
// int ReleaseDC(
//   [in] HWND hWnd,
//   [in] HDC  hDC
// );

int ReleaseDC(
    HWND hWnd,
    HDC  hDC
);

//int memset(int dest, int c, int count);
//void memset(int dest, int c, int count);
void *memset(void *dest, int c, int count);

//#define RtlZeroMemory(Destination,Length) memset((Destination),0,(Length))
#define ZeroMemory(Destination,Length) memset((Destination),0,(Length))

#endif