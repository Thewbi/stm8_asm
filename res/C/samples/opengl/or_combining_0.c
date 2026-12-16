// res\C\samples\opengl\or_combining_0.c

#include <wingdi.h>

int main() {

    // #define PFD_DOUBLEBUFFER            0x00000001 == 00000001
    // #define PFD_DRAW_TO_WINDOW          0x00000004 == 00000100
    // #define PFD_SUPPORT_OPENGL          0x00000020 == 00100000
    // ----------------------------------------------------------
    //                                     0x00000025 == 00100101 == 37

    int combo = PFD_DRAW_TO_WINDOW |       // Format Must Support Window
        PFD_SUPPORT_OPENGL |               // Format Must Support OpenGL
        PFD_DOUBLEBUFFER;

    if (combo == 37) {
        return 0;
    }

    return combo;
}