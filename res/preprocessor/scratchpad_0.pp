// res\C\samples\opengl\opengl_texture_1.c

// https://github.com/gamedev-net/nehe-opengl/blob/master/vc/Lesson01/Lesson1.cpp

#include <windows.h>
#include <wingdi.h>
#include <gl.h>
#include <glu.h>
#include <glew.h>

struct SampleFramebuffer {
    GLuint fbo;
    GLuint colorTex;
};

// 1. Creates a 256x256 FBO filled with a red/blue checkerboard pattern
SampleFramebuffer createSample256FBO() {
    const GLsizei width = 256;
    const GLsizei height = 256;

    /*
    // Generate 256x256 RGBA8 sample pixel data on the CPU
    std::vector<GLubyte> pixels(width * height * 4);
    for (int y = 0; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            int index = (y * width + x) * 4;
            // Create 32x32 pixel checker squares
            bool isEven = ((x / 32) + (y / 32)) % 2 == 0;

            pixels[index + 0] = isEven ? 255 : 0;   // Red
            pixels[index + 1] = 0;                  // Green
            pixels[index + 2] = isEven ? 0 : 255;   // Blue
            pixels[index + 3] = 255;                // Alpha
        }
    }
    */

    struct SampleFramebuffer result;

    // Create and populate the 256x256 texture
    glGenTextures(1, &result.colorTex);

    glBindTexture(GL_TEXTURE_2D, result.colorTex);

    //glTexImage2D(
    //    GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
    //    GL_RGBA, GL_UNSIGNED_BYTE, pixels.data()
    //);
/*
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
    glBindTexture(GL_TEXTURE_2D, 0);

    // Create the FBO and attach the texture
    glGenFramebuffers(1, &result.fbo);
    glBindFramebuffer(GL_FRAMEBUFFER, result.fbo);
    glFramebufferTexture2D(
        GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, result.colorTex, 0
    );

    // Verify that the framebuffer is complete
    if (glCheckFramebufferStatus(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE) {
        std::cerr << "Error: Source framebuffer is incomplete!" << std::endl;
    }

    glBindFramebuffer(GL_FRAMEBUFFER, 0);
    */

    return result;
}

/**/
LRESULT WndProc(HWND hwnd, UINT uMsg, WPARAM wParam, LPARAM lParam) {
    switch (uMsg) {
    //case WM_PAINT: {
    //    PAINTSTRUCT ps;
    //    HDC hdc = BeginPaint(hwnd, &ps);
    //    // Hier zeichnen
    //    EndPaint(hwnd, &ps);
    //    return 0;
    //}
    case WM_DESTROY:
        PostQuitMessage(0);
        return 0;
    default:
        return DefWindowProcW(hwnd, uMsg, wParam, lParam);
    }
    //return DefWindowProcW(hwnd, uMsg, wParam, lParam);
}

// Resize And Initialize The GL Window
GLvoid ReSizeGLScene(GLsizei width, GLsizei height)
{
    if (height == 0) // Prevent A Divide By Zero By
    {
        height = 1; // Making Height Equal One
    }
    glViewport(0, 0, width, height); // Reset The Current Viewport
    glMatrixMode(GL_PROJECTION); // Select The Projection Matrix
    glLoadIdentity(); // Reset The Projection Matrix

/*
    // Calculate The Aspect Ratio Of The Window
    //gluPerspective(45.0f, (GLfloat)width / (GLfloat)height, 0.1f, 100.0f);
    float field_of_view_y = 45.0f;
    float width_as_float = (GLfloat) width;
    float height_as_float = (GLfloat) height;
    float aspect_ratio = width_as_float / height_as_float;
    float zNear = 0.1f;
    float zFar = 100.0f;
    gluPerspective(field_of_view_y, aspect_ratio, zNear, zFar);
*/

    double field_of_view_y = 45.0;
    //float width_as_float = (GLfloat) width;
    double width_as_float = 640.0;
    //float height_as_float = (GLfloat) height;
    double height_as_float = 480.0;
    double aspect_ratio = width_as_float / height_as_float;
    double zNear = 0.1;
    double zFar = 100.0;
    gluPerspective(field_of_view_y, aspect_ratio, zNear, zFar);

    glMatrixMode(GL_MODELVIEW); // Select The Modelview Matrix
    glLoadIdentity(); // Reset The Modelview Matrix
}

int InitGL()                                            // All Setup For OpenGL Goes Here
{
    glShadeModel(GL_SMOOTH);                            // Enable Smooth Shading
    glClearColor(0.2f, 0.0f, 0.0f, 0.5f);               // Black Background
    glClearDepth(1.1);                                 // Depth Buffer Setup
    glEnable(GL_DEPTH_TEST);                            // Enables Depth Testing
    glDepthFunc(GL_LEQUAL);                             // The Type Of Depth Testing To Do
    glHint(GL_PERSPECTIVE_CORRECTION_HINT, GL_NICEST);  // Really Nice Perspective Calculations

    return 1;                                           // Initialization Went OK
}

// Allocate 12,288 bytes (64 width * 64 height * 3 RGB channels)
void createCheckerboardData(unsigned char* buffer, int width, int height) {
    int y;
    for (y = 0; y < height; ++y) {
        int x;
        for (x = 0; x < width; ++x) {
            int index = (y * width + x) * 3;

    //        // Create 8x8 pixel checker squares
    //        //bool isWhite = ((x / 8) % 2) ^ ((y / 8) % 2);
            //int isWhite = 0;
            //unsigned char color = isWhite ? 255 : 0;

            unsigned char color = 0;

            //buffer[index + 0] = color; // Red
            //buffer[index + 1] = color; // Green
            //buffer[index + 2] = color; // Blue
        }
    }
}

//GLuint initTexture(unsigned char* imageData, int width, int height) {
GLuint initTexture() {

    GLuint textureID = 0;
    glGenTextures(1, &textureID);
    glBindTexture(GL_TEXTURE_2D, textureID);

    // Set texture wrapping and filtering (required for the texture to display)
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
    glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);

    // 64 * 64 * 3
    int width = 64;
    int height = 64;
    unsigned char imageData[12288];

    //int i;
    //for (i = 0; i < 12288; i++) {
    //    imageData[i] = 134;
    //}

/*
    // 64 x 64 = 4096
    // 4096 x 3 = 12288
    int i;
    for (i = 0; i < 4096; i++) {

        int j = i*3;
        imageData[j] = 134;
        j++;
        imageData[j] = 134;
        j++;
        imageData[j] = 134;
    }
*/

/**/
    int y;
    for (y = 0; y < height; y++) {

        int x;
        for (x = 0; x < width; x++) {

            int test = y * width + x;

            //int test = y;
            int index = test * 3;

            //int index = 0;

    //        // Create 8x8 pixel checker squares
            int isWhite = ((x / 8) % 2) ^ ((y / 8) % 2);
            //int isWhite = 0;
            unsigned char color = isWhite ? 255 : 0;

            //unsigned char color = 255;

            int j = index;
            imageData[j] = color; // Red
            j++;
            imageData[j] = color; // Green
            j++;
            imageData[j] = color; // Blue
        }
    }


    // Upload the image data to the GPU
    glTexImage2D(GL_TEXTURE_2D, 0, GL_RGB, width, height, 0, GL_RGB, GL_UNSIGNED_BYTE, imageData);

    return textureID;
}
/**/

// Here's Where We Do All The Drawing
//int DrawGLScene(GLvoid)
int DrawGLScene(GLuint textureID)
{
    glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT); // Clear Screen And Depth Buffer
    glLoadIdentity();                                   // Reset The Current Modelview Matrix

    glMatrixMode(GL_MODELVIEW);
    glLoadIdentity();

    //gluLookAt(0.0f, 0.0f, 5.0f,   // Kamera
    //    0.0f, 0.0f, 0.0f,   // Ziel
    //    0.0f, 1.0f, 0.0f);  // Up-Vektor

    //float z = -5.0f;
    //glTranslatef(0.0f, 0.0f, z);
    glTranslatef(0.0f, 0.0f, -5.0f);

/*
    glLineWidth(3.0f);
    glBegin(GL_LINES);
    glVertex2f(0.0f, 0.0f);
    glVertex2f(1.0f, 1.0f);
    glEnd();
*/

/*
    //glColor3f(0.1f, 0.85f, 0.2f); // Festive green (optional)
    glLineWidth(3.0f);
    glBegin(3); // GL_LINE_STRIP = 3

        // Left side (from trunk base up to peak)
        glVertex2f(-0.25f, -1.70f);
        glVertex2f(-0.25f, -1.10f);
        glVertex2f(-1.40f, -1.10f);
        glVertex2f(-0.70f, -0.30f);
        glVertex2f(-1.10f, -0.30f);
        glVertex2f(-0.45f,  0.50f);
        glVertex2f(-0.80f,  0.50f);
        glVertex2f( 0.00f,  1.70f);

        // Right side (from peak back down to trunk base)
        glVertex2f( 0.80f,  0.50f);
        glVertex2f( 0.45f,  0.50f);
        glVertex2f( 1.10f, -0.30f);
        glVertex2f( 0.70f, -0.30f);
        glVertex2f( 1.40f, -1.10f);
        glVertex2f( 0.25f, -1.10f);
        glVertex2f( 0.25f, -1.70f);
        glVertex2f(-0.25f, -1.70f);

    glEnd();
*/

    //glClear(GL_COLOR_BUFFER_BIT);

    glEnable(GL_TEXTURE_2D);
    glBindTexture(GL_TEXTURE_2D, textureID);

    // Reset color to white so the texture renders with its true colors
    glColor3f(1.0f, 1.0f, 1.0f);

    glBegin(GL_QUADS);
        // Bottom-Left
        glTexCoord2f(0.0f, 0.0f);
        glVertex2f(-0.5f, -0.5f);

        // Bottom-Right
        glTexCoord2f(1.0f, 0.0f);
        glVertex2f( 0.5f, -0.5f);

        // Top-Right
        glTexCoord2f(1.0f, 1.0f);
        glVertex2f( 0.5f,  0.5f);

        // Top-Left
        glTexCoord2f(0.0f, 1.0f);
        glVertex2f(-0.5f,  0.5f);
    glEnd();

    glDisable(GL_TEXTURE_2D);
    glFlush();

    return 1;                                           // Everything Went OK
}

// in order to compile this application in MSVC using main() instead of WinMain(),
// set Project Properties : Configuration Properties : Linker : System : SubSystem to Console ( SUBSYSTEM : CONSOLE)
int main() {

    // int WINAPI WinMain(HINSTANCE hInstance,
    //     HINSTANCE hPrevInstance,
    //     LPSTR pCmdLine,
    //     int nCmdShow) {
    HMODULE hInstanceModule = GetModuleHandleW(0);

    WNDCLASSEXW window_class;
    ZeroMemory(&window_class, 0x50);
    window_class.cbSize = 0x50;                     // 4 byte (+0)
    window_class.style = 3;                         // 4 byte (+4)
    window_class.lpfnWndProc = WndProc;          // 8 byte (+8)
    //window_class.lpfnWndProc = DefWindowProcW;
    window_class.cbClsExtra = 0;                    // 4 byte (32-Bit: +12, 64-Bit: +16)
    window_class.cbWndExtra = 0;                    // 4 byte (32-Bit: +16)
    //window_class.hInstance = hInstance;            // 8 byte (32-Bit: +24)
    window_class.hInstance = hInstanceModule;
    window_class.hIcon = 0;                         // 8 byte (32-Bit: +32)
    window_class.hCursor = 0;                       // 8 byte (32-Bit: +40)
    // window_class.hbrBackground = COLOR_HOTLIGHT; // 8 byte (32-Bit: +48)
    window_class.hbrBackground = 27;
    // window_class.lpszMenuName = NULL;            // 8 byte (32-Bit: +56)
    window_class.lpszMenuName = 0;
    //window_class.lpszClassName = L"GLSample";     // 8 byte (32-Bit: +64)
    window_class.lpszClassName = "L(GLSample)";
    window_class.hIconSm = 0;                       // 8 byte (32-Bit: +72)

    long register_class_result = RegisterClassExW(&window_class);

    HWND hWnd = CreateWindowExW(
        0,                                  // #0  - [register ecx] - Optional window styles.

        // L"GLSample",                     // #1  - [register rdx] - Window class
        "L(GLSample)",

        //L"Learn to Program Windows",      // #2  - [register  r8] - Window text
        "L(GLSample)",

        //WS_OVERLAPPEDWINDOW,              // #3  - [register r9d] - Window style, the parser fails to compile the ORed options
        //WS_VISIBLE,
        0x00CF0000,

        CW_USEDEFAULT,                      // #4  - [stack,push 8th] - Size and position
        CW_USEDEFAULT,                      // #5  - [stack,push 7th] - Size and position
        CW_USEDEFAULT,                      // #6  - [stack,push 6th] - Size and position
        CW_USEDEFAULT,                      // #7  - [stack,push 5th] - Size and position

        NULL,                               // #8  - [stack,push 4th] - Parent window

        NULL,                               // #9  - [stack,push 3rd] - Menu

        //hInstance,                        // #10 - [stack,push 2nd] - Instance handle
        hInstanceModule,

        NULL                                // #11 - [stack,push 1st] - Additional application data
    );

    HDC hDC = GetDC(hWnd);
    if (hDC == 0) {
        return 1;
    }

    int bits = 16;

    PIXELFORMATDESCRIPTOR pfd;
    pfd.nSize = 40;                          // Size Of This Pixel Format Descriptor
    pfd.nVersion = 1;                       // Version Number
    DWORD dwFlags = PFD_DRAW_TO_WINDOW |    // Format Must Support Window
        PFD_SUPPORT_OPENGL |                // Format Must Support OpenGL
        PFD_DOUBLEBUFFER;                   // Must Support Double Buffering
    pfd.iPixelType = PFD_TYPE_RGBA;          // Request An RGBA Format
    pfd.cColorBits = bits;                   // Select Our Color Depth

    // Color Bits Ignored
    pfd.cRedBits = 0;
    pfd.cRedShift = 0;
    pfd.cGreenBits = 0;
    pfd.cGreenShift = 0;
    pfd.cBlueBits = 0;
    pfd.cBlueShift = 0;

    pfd.cAlphaBits = 0;     // No Alpha Buffer
    pfd.cAlphaShift = 0;    // Shift Bit Ignored
    pfd.cAccumBits = 0;     // No Accumulation Buffer

    // Accumulation Bits Ignored
    pfd.cAccumRedBits = 0;
    pfd.cAccumGreenBits = 0;
    pfd.cAccumBlueBits = 0;
    pfd.cAccumAlphaBits = 0;

    pfd.cDepthBits = 16;                // 16Bit Z-Buffer (Depth Buffer)
    pfd.cStencilBits = 0;               // No Stencil Buffer
    pfd.cAuxBuffers = 0;                // No Auxiliary Buffer
    pfd.iLayerType = PFD_MAIN_PLANE;    // Main Drawing Layer
    pfd.bReserved = 0;                  // Reserved

    // Layer Masks Ignored
    pfd.dwLayerMask = 0;
    pfd.dwVisibleMask = 0;
    pfd.dwDamageMask = 0;

/*
    PIXELFORMATDESCRIPTOR pfd =         // pfd Tells Windows How We Want Things To Be
    {
        sizeof(PIXELFORMATDESCRIPTOR),  // Size Of This Pixel Format Descriptor
        1,                              // Version Number
        PFD_DRAW_TO_WINDOW |            // Format Must Support Window
        PFD_SUPPORT_OPENGL |            // Format Must Support OpenGL
        PFD_DOUBLEBUFFER,               // Must Support Double Buffering
        PFD_TYPE_RGBA,                  // Request An RGBA Format
        bits,                           // Select Our Color Depth
        0, 0, 0, 0, 0, 0,               // Color Bits Ignored
        0,                              // No Alpha Buffer
        0,                              // Shift Bit Ignored
        0,                              // No Accumulation Buffer
        0, 0, 0, 0,                     // Accumulation Bits Ignored
        16,                             // 16Bit Z-Buffer (Depth Buffer)
        0,                              // No Stencil Buffer
        0,                              // No Auxiliary Buffer
        PFD_MAIN_PLANE,                 // Main Drawing Layer
        0,                              // Reserved
        0, 0, 0                         // Layer Masks Ignored
    };
*/
    //GLuint pixelFormat; // Holds The Results After Searching For A Match
    int pixelFormat = ChoosePixelFormat(hDC, &pfd);
    if (pixelFormat == 0) {
        return 2;
    }

    int set_pixel_format_result = SetPixelFormat(hDC, pixelFormat, &pfd);
    if (set_pixel_format_result == 0) {
        return 3;
    }

    HGLRC hRC;
    hRC = wglCreateContext(hDC);

    wglMakeCurrent(hDC, hRC);

    //GLenum glew_init_result = glewInit();
    //if (glew_init_result != GLEW_OK) {
    //    return 4;
    //}

    // Initialization (call once before your render loop)
    //SampleFramebuffer src = createSample256FBO();

    ShowWindow(hWnd, SW_SHOWNORMAL);

    //int width = 256;
    //int height = 256;
    int width = 640;
    int height = 480;
    ReSizeGLScene(width, height);

    InitGL();

    // 64 * 64 * 3
    unsigned char imageData[12288];
    //createCheckerboardData(imageData, 64, 64);
    //GLuint textureID = initTexture(imageData, 64, 64);
    GLuint textureID = initTexture();
    //GLuint textureID = 0;

    MSG msg;

    int done = 0;
    while (!done)                                   // Loop That Runs While done=FALSE
    {
        if (PeekMessageW(&msg, NULL, 0, 0, PM_REMOVE))    // Is There A Message Waiting?
        {
            //if (msg.message == WM_QUIT)                // Have We Received A Quit Message?
            //{
            //    done = TRUE;                            // If So done=TRUE
            //}
            //else                                    // If Not, Deal With Window Messages
            //{
                TranslateMessage(&msg);                // Translate The Message
                DispatchMessageW(&msg);                // Dispatch The Message
            //}
        }
        else                                        // If There Are No Messages
        {
            // Draw The Scene.  Watch For ESC Key And Quit Messages From DrawGLScene()
            //if (active)                                // Program Active?
            //{
                //if (keys[VK_ESCAPE])                // Was ESC Pressed?
                //{
                //    done = TRUE;                        // ESC Signalled A Quit
                //}
                //else                                // Not Time To Quit, Update Screen
                //{
                    DrawGLScene(textureID);                    // Draw The Scene
                    SwapBuffers(hDC);                // Swap Buffers (Double Buffering)
                //}
            //}

            //if (keys[VK_F1])                        // Is F1 Being Pressed?
            //{
            //    keys[VK_F1] = FALSE;                    // If So Make Key FALSE
            //    KillGLWindow();                        // Kill Our Current Window
            //    fullscreen = !fullscreen;                // Toggle Fullscreen / Windowed Mode
            //    // Recreate Our OpenGL Window
            //    if (!CreateGLWindow("NeHe's OpenGL Framework", 640, 480, 16, fullscreen))
            //    {
            //        return 0;                        // Quit If Window Was Not Created
            //    }
            //}
        }
    }

    //MSG msg;
    //while (GetMessageW(&msg, NULL, 0, 0)) {
    //    TranslateMessage(&msg);
    //    DispatchMessageW(&msg);
    //}

    //int result_release_dc = ReleaseDC(hWnd, hDC);
    //if (result_release_dc == 0) {
    //    return 4;
    //}
    //if (hDC && !ReleaseDC(hWnd, hDC)) // Are We Able To Release The DC
    //{
    //  MessageBox(NULL,"Release Device Context Failed.","SHUTDOWN ERROR",MB_OK | MB_ICONINFORMATION);
    //  hDC=NULL; // Set DC To NULL
    //}

    //BOOL result_destroy_window = DestroyWindow(hWnd);
    //if (result_destroy_window == 0) {
    //    return 5;
    //}
    //if (hWnd && !DestroyWindow(hWnd)) // Are We Able To Destroy The Window?
    //{
    //  MessageBox(NULL,"Could Not Release hWnd.","SHUTDOWN ERROR",MB_OK | MB_ICONINFORMATION);
    //  hWnd=NULL; // Set hWnd To NULL
    //}

    //UnregisterClassW("L(GLSample)", hInstanceModule);
    //if (!UnregisterClass("OpenGL", hInstance)) // Are We Able To Unregister Class
    //{
    //  //MessageBox(NULL,"Could Not Unregister Class.","SHUTDOWN ERROR",MB_OK | MB_ICONINFORMATION);
    //  //hInstance=NULL; // Set hInstance To NULL
    //}

    return 0;
}