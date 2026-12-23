// res\C\samples\c_samples\fwrite_3.c

#pragma pack (1)

#include <windows.h>
#include <stdint.h>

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

//struct Date {
//    int year;
//    int month;
//    int day;
//};

// size: 14 byte
struct BmpHeader {
	char bitmapSignatureBytes_0;        // = { 'B', 'M' };
    char bitmapSignatureBytes_1;        // = { 'B', 'M' };
	uint32_t sizeOfBitmapFile;          // = 54 + 786432; // total size of bitmap file
	uint32_t reservedBytes;             // = 0;
	uint32_t pixelDataOffset;           // = 54;
};

// size: 40 byte
struct BmpInfoHeader {
	uint32_t    sizeOfThisHeader;       // = 40;
	int32_t     width;                  // = 512; // in pixels
	int32_t     height;                 // = 512; // in pixels
	uint16_t    numberOfColorPlanes;    // = 1; // must be 1
	uint16_t    colorDepth;             // = 24;
	uint32_t    compressionMethod;      // = 0;
	uint32_t    rawBitmapDataSize;      // = 0; // generally ignored
	int32_t     horizontalResolution;   // = 3780; // in pixel per meter
	int32_t     verticalResolution;     // = 3780; // in pixel per meter
	uint32_t    colorTableEntries;      // = 0;
	uint32_t    importantColors;        // = 0;
};

// size: 3 byte
struct Pixel {
	uint8_t blue;                       // = 0; // = 255;
	uint8_t green;                      // = 0; //  = 255;
	uint8_t red;                        // = 255;
};

int main() {

    int file_handle = 0;

    //file_handle = CreateFileA(
    //    "C:\\users\\lapto\\temp\\test.bmp",
    //    0x10000000,     // dwDesiredAccess (GENERIC_READ: 0x80000000) (GENERIC_WRITE: 0x40000000)
    //    0,              // dwShareMode (FILE_SHARE_READ: 0x00000001) (FILE_SHARE_WRITE: 0x00000002)
    //    0,              // lpSecurityAttributes
    //    0,              // dwCreationDisposition (OPEN_EXISTING: 3)
    //    0x80,           // dwFlagsAndAttributes (FILE_ATTRIBUTE_READONLY: 1, FILE_ATTRIBUTE_NORMAL: 0x80)
    //    4               // hTemplateFile
    //);

    file_handle = CreateFileA(
        "C:\\users\\lapto\\temp\\test.bmp",
        GENERIC_WRITE,          // dwDesiredAccess
        0,                      // dwShareMode
        0,                      // lpSecurityAttributes
        //CREATE_NEW,             // dwCreationDisposition
        CREATE_ALWAYS,
        FILE_ATTRIBUTE_NORMAL,  // dwFlagsAndAttributes
        0                       // hTemplateFile
    );

    struct BmpHeader bmp_header_1;
    bmp_header_1.bitmapSignatureBytes_0     = 'B';
    bmp_header_1.bitmapSignatureBytes_1     = 'M';
    bmp_header_1.sizeOfBitmapFile           = 786486;
    bmp_header_1.reservedBytes              = 0;
    bmp_header_1.pixelDataOffset            = 54;

    unsigned char* lpBuffer = &bmp_header_1;

    int result = WriteFile(
        file_handle,        // hFile - file handle
        lpBuffer,           // buffer
        14,                 // nNumberOfBytesToRead
        0,                  // lpNumberOfBytesRead
        0                   // lpOverlapped
    );

    struct BmpInfoHeader bmp_info_header_1;
    bmp_info_header_1.sizeOfThisHeader      = 40;
    bmp_info_header_1.width                 = 512; // in pixels
    bmp_info_header_1.height                = 512; // in pixels
    bmp_info_header_1.numberOfColorPlanes   = 1; // must be 1
    bmp_info_header_1.colorDepth            = 24;
    bmp_info_header_1.compressionMethod     = 0;
    bmp_info_header_1.rawBitmapDataSize     = 0; // generally ignored
    bmp_info_header_1.horizontalResolution  = 3780; // in pixel per meter
    bmp_info_header_1.verticalResolution    = 3780; // in pixel per meter
    bmp_info_header_1.colorTableEntries     = 0;
    bmp_info_header_1.importantColors       = 0;

    lpBuffer = &bmp_info_header_1;

    result = WriteFile(
        file_handle,        // hFile - file handle
        lpBuffer,           // buffer
        40,                 // nNumberOfBytesToRead
        0,                  // lpNumberOfBytesRead
        0                   // lpOverlapped
    );

    struct Pixel pixel_1;
    pixel_1.blue = 0;
    pixel_1.green = 0;
    pixel_1.red = 255;

    lpBuffer = &pixel_1;

    // writing pixel data
	//size_t numberOfPixels = bmpInfoHeader.width * bmpInfoHeader.height;

    // 512 x 512 == 262144
    int i = 0;
	for (i = 0; i < 262144; i++) {
        result = WriteFile(
            file_handle,        // hFile - file handle
            lpBuffer,           // buffer
            3,                  // nNumberOfBytesToRead
            0,                  // lpNumberOfBytesRead
            0                   // lpOverlapped
        );
	}

    return 0;
}