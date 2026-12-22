#ifndef WIN_GDI_H_
#define WIN_GDI_H_

#include <windows.h>

/* pixel types */
#define PFD_TYPE_RGBA        0
#define PFD_TYPE_COLORINDEX  1

/* layer types */
#define PFD_MAIN_PLANE       0
#define PFD_OVERLAY_PLANE    1
#define PFD_UNDERLAY_PLANE   (-1)

/* PIXELFORMATDESCRIPTOR flags */
#define PFD_DOUBLEBUFFER            0x00000001
#define PFD_STEREO                  0x00000002
#define PFD_DRAW_TO_WINDOW          0x00000004
#define PFD_DRAW_TO_BITMAP          0x00000008
#define PFD_SUPPORT_GDI             0x00000010
#define PFD_SUPPORT_OPENGL          0x00000020
#define PFD_GENERIC_FORMAT          0x00000040
#define PFD_NEED_PALETTE            0x00000080
#define PFD_NEED_SYSTEM_PALETTE     0x00000100
#define PFD_SWAP_EXCHANGE           0x00000200
#define PFD_SWAP_COPY               0x00000400
#define PFD_SWAP_LAYER_BUFFERS      0x00000800
#define PFD_GENERIC_ACCELERATED     0x00001000
#define PFD_SUPPORT_DIRECTDRAW      0x00002000
#define PFD_DIRECT3D_ACCELERATED    0x00004000
#define PFD_SUPPORT_COMPOSITION     0x00008000

/* PIXELFORMATDESCRIPTOR flags for use in ChoosePixelFormat only */
#define PFD_DEPTH_DONTCARE          0x20000000
#define PFD_DOUBLEBUFFER_DONTCARE   0x40000000
#define PFD_STEREO_DONTCARE         0x80000000

// https://learn.microsoft.com/de-de/windows/win32/api/wingdi/ns-wingdi-pixelformatdescriptor
//
// typedef struct tagPIXELFORMATDESCRIPTOR {
//   WORD  nSize;
//   WORD  nVersion;
//   DWORD dwFlags;
//   BYTE  iPixelType;
//   BYTE  cColorBits;
//   BYTE  cRedBits;
//   BYTE  cRedShift;
//   BYTE  cGreenBits;
//   BYTE  cGreenShift;
//   BYTE  cBlueBits;
//   BYTE  cBlueShift;
//   BYTE  cAlphaBits;
//   BYTE  cAlphaShift;
//   BYTE  cAccumBits;
//   BYTE  cAccumRedBits;
//   BYTE  cAccumGreenBits;
//   BYTE  cAccumBlueBits;
//   BYTE  cAccumAlphaBits;
//   BYTE  cDepthBits;
//   BYTE  cStencilBits;
//   BYTE  cAuxBuffers;
//   BYTE  iLayerType;
//   BYTE  bReserved;
//   DWORD dwLayerMask;
//   DWORD dwVisibleMask;
//   DWORD dwDamageMask;
// } PIXELFORMATDESCRIPTOR, *PPIXELFORMATDESCRIPTOR, *LPPIXELFORMATDESCRIPTOR;

// size: 40 byte
struct tagPIXELFORMATDESCRIPTOR {
    WORD  nSize;
    WORD  nVersion;
    DWORD dwFlags;
    BYTE  iPixelType;
    BYTE  cColorBits;
    BYTE  cRedBits;
    BYTE  cRedShift;
    BYTE  cGreenBits;
    BYTE  cGreenShift;
    BYTE  cBlueBits;
    BYTE  cBlueShift;
    BYTE  cAlphaBits;
    BYTE  cAlphaShift;
    BYTE  cAccumBits;
    BYTE  cAccumRedBits;
    BYTE  cAccumGreenBits;
    BYTE  cAccumBlueBits;
    BYTE  cAccumAlphaBits;
    BYTE  cDepthBits;
    BYTE  cStencilBits;
    BYTE  cAuxBuffers;
    BYTE  iLayerType;
    BYTE  bReserved;
    DWORD dwLayerMask;
    DWORD dwVisibleMask;
    DWORD dwDamageMask;
};
typedef struct tagPIXELFORMATDESCRIPTOR PIXELFORMATDESCRIPTOR;

// https://learn.microsoft.com/de-de/windows/win32/api/wingdi/nf-wingdi-choosepixelformat
// int ChoosePixelFormat(
//   HDC                         hdc,
//   const PIXELFORMATDESCRIPTOR *ppfd
// );
int ChoosePixelFormat(
  HDC                   hdc,
  PIXELFORMATDESCRIPTOR *ppfd
);

// https://learn.microsoft.com/de-de/windows/win32/api/wingdi/nf-wingdi-setpixelformat
//
// BOOL SetPixelFormat(
//   HDC                         hdc,
//   int                         format,
//   const PIXELFORMATDESCRIPTOR *ppfd
// );
BOOL SetPixelFormat(
  HDC                         hdc,
  int                         format,
  PIXELFORMATDESCRIPTOR *ppfd
);

// https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-wglcreatecontext
HGLRC wglCreateContext(
  HDC unnamedParam1
);

BOOL wglMakeCurrent(
  HDC   unnamedParam1,
  HGLRC unnamedParam2
);

// https://learn.microsoft.com/de-de/windows/win32/api/wingdi/nf-wingdi-swapbuffers
BOOL SwapBuffers(
  HDC unnamedParam1
);

#endif