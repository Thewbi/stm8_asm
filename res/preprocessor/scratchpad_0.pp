// res\C\samples\c_samples\fopen_2.c

//#include <windows.h>

#define GENERIC_WRITE           0x40000000
#define FILE_ATTRIBUTE_NORMAL   0x00000080
#define CREATE_NEW              1

int CreateFileA(char *lpFileName,
    int dwDesiredAccess,
    int dwShareMode,
    int lpSecurityAttributes,
    int dwCreationDisposition,
    int dwFlagsAndAttributes,
    int hTemplateFile);

int GetLastError();

int main() {

    // https://learn.microsoft.com/de-de/windows/win32/api/fileapi/nf-fileapi-createfilea
    //
    // HANDLE CreateFileA(
    //  [in]           LPCSTR                lpFileName,
    //  [in]           DWORD                 dwDesiredAccess,
    //  [in]           DWORD                 dwShareMode,
    //  [in, optional] LPSECURITY_ATTRIBUTES lpSecurityAttributes,
    //  [in]           DWORD                 dwCreationDisposition,
    //  [in]           DWORD                 dwFlagsAndAttributes,
    //  [in, optional] HANDLE                hTemplateFile
    // );

    int file_handle = 0;
    //file_handle = CreateFileA(
    //    //"C:\\Users\\lapto\\source\\repos\\x64_test\\x64\\Debug\\test.txt", // lpFileName
    //    "C:\\Users\\lapto\\temp\\fopen_2_test.txt",
    //    GENERIC_WRITE, // dwDesiredAccess
    //    0,          // dwShareMode
    //    0,          // lpSecurityAttributes
    //    CREATE_NEW,          // dwCreationDisposition
    //    FILE_ATTRIBUTE_NORMAL,       // dwFlagsAndAttributes
    //    0           // hTemplateFile
    //);

    file_handle = CreateFileA(
        "C:\\Users\\lapto\\temp\\fopen_2_test.txt",     // lpFileName
        GENERIC_WRITE,                                  // dwDesiredAccess
        0,                                              // dwShareMode
        0,                                              // lpSecurityAttributes
        CREATE_NEW,                                     // dwCreationDisposition
        FILE_ATTRIBUTE_NORMAL,                          // dwFlagsAndAttributes
        0                                               // hTemplateFile
    );

    // INVALID_HANDLE_VALUE 0xFFFF..FF == -1
    if (file_handle == -1) {
        //print_string("CreateFileA() failed!");
        return GetLastError();
    }

    return 0;
}