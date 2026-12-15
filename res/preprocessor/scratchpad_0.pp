// res\C\samples\c_samples\fopen_2.c

#include <windows.h>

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

    int file_handle = CreateFileA(
        "C:\\Users\\lapto\\temp\\fopen_2_test.txt",
        GENERIC_WRITE,          // dwDesiredAccess
        0,                      // dwShareMode
        0,                      // lpSecurityAttributes
        //CREATE_NEW,             // dwCreationDisposition
        CREATE_ALWAYS,
        FILE_ATTRIBUTE_NORMAL,  // dwFlagsAndAttributes
        0                       // hTemplateFile
    );

    // INVALID_HANDLE_VALUE 0xFFFF..FF == -1
    if (file_handle == -1) {
        print_string("CreateFileA() failed!");
        return GetLastError();
    }

    return 0;
}