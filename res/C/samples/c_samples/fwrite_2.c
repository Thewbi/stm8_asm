// res\C\samples\c_samples\fwrite_2.c

int CreateFileA(char* lpFileName,
    int dwDesiredAccess,
    int dwShareMode,
    int lpSecurityAttributes,
    int dwCreationDisposition,
    int dwFlagsAndAttributes,
    int hTemplateFile);

int WriteFile(
    int hFile,
    char* lpBuffer,
    int nNumberOfBytesToWrite,
    long lpNumberOfBytesWritten,
    long lpOverlapped);

struct Date {
    int year;
    int month;
    int day;
};

int main() {

    int file_handle = 0;

    file_handle = CreateFileA(
        "C:\\users\\lapto\\temp\\struct_write_to_file_0.bindat",
        0x10000000,     // dwDesiredAccess (GENERIC_READ: 0x80000000) (GENERIC_WRITE: 0x40000000)
        0,              // dwShareMode (FILE_SHARE_READ: 0x00000001) (FILE_SHARE_WRITE: 0x00000002)
        0,              // lpSecurityAttributes
        0,              // dwCreationDisposition (OPEN_EXISTING: 3)
        0x80,           // dwFlagsAndAttributes (FILE_ATTRIBUTE_READONLY: 1, FILE_ATTRIBUTE_NORMAL: 0x80)
        4               // hTemplateFile
    );

    struct Date date_1;
    date_1.year = 0x03;
    date_1.month = 0x02;
    date_1.day = 0x01;

    unsigned char* lpBuffer = &date_1;

    int result = WriteFile(
        file_handle,        // hFile - file handle
        lpBuffer,
        12,                 // nNumberOfBytesToRead
        0,                  // lpNumberOfBytesRead
        0                   // lpOverlapped
    );

    return 0;
}