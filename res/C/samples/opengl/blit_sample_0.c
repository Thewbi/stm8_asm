// res\C\samples\opengl\blit_sample_0.c

// subsystem windows: project properties > Linker > system > subsystem: windows
//
// GLEW the extension wrangler is a library that helps working with OpenGL extensions
// such as framebuffers. Windows does not come with glew, you need to download the release
// (https://github.com/nigels-com/glew/releases/download/glew-2.3.1/glew-2.3.1-win32.zip)
// unzip, then add the include and lib folders to the MSVC linker. You need to use
// glew32s.lib as an additional dependency.

// Includes

#include <windows.h>

#include <glew.h>

//#include <iostream>
//#include <gl/gl.h>
//#include <GL/glew.h>

//#define GLEW_STATIC // Remove this line if linking dynamically against glew32.dll
//#include <GL/glew.h>
//#include <GLFW/glfw3.h>
//#include <vector>

//#include <cstdint>
//#include <cstdlib>
//#include <algorithm>

// Function Declarations

LRESULT WndProc(HWND hWnd, UINT message, WPARAM wParam, LPARAM lParam);
void EnableOpenGL(HWND hWnd, HDC* hDC, HGLRC* hRC);
void DisableOpenGL(HWND hWnd, HDC hDC, HGLRC hRC);

// Helper struct to hold our FBO and its backing texture
struct SampleFramebuffer {
    GLuint fbo;
    GLuint colorTex;
};


// 1. Creates a 256x256 FBO filled with a red/blue checkerboard pattern
SampleFramebuffer createSample256FBO() {
    GLsizei width = 256;
    GLsizei height = 256;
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
    SampleFramebuffer result;
/*
    // Create and populate the 256x256 texture
    glGenTextures(1, &result.colorTex);
    glBindTexture(GL_TEXTURE_2D, result.colorTex);
    glTexImage2D(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels.data()
    );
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

/*
void updateTextureSimple(GLuint textureID, const std::vector<GLubyte>& newPixels) {
    const GLsizei width = 256;
    const GLsizei height = 256;

    glBindTexture(GL_TEXTURE_2D, textureID);

    // 1. Orphan the old texture storage to prevent GPU-CPU sync stalls
    glTexImage2D(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, nullptr
    );

    // 2. Upload the new 256x256 pixel data into the fresh storage
    glTexSubImage2D(
        GL_TEXTURE_2D, 0, 0, 0, width, height,
        GL_RGBA, GL_UNSIGNED_BYTE, newPixels.data()
    );

    glBindTexture(GL_TEXTURE_2D, 0);
}

void blit256Buffer(GLuint srcFBO, GLuint dstFBO = 0) {
    const GLint width = 256;
    const GLint height = 256;

    // 1. Bind the source FBO for reading and the destination FBO for drawing
    glBindFramebuffer(GL_READ_FRAMEBUFFER, srcFBO);
    glBindFramebuffer(GL_DRAW_FRAMEBUFFER, dstFBO);

    // 2. Specify which color attachment to read from and draw to
    glReadBuffer(GL_COLOR_ATTACHMENT0);
    glDrawBuffer(dstFBO == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0);

    // 3. Copy the 256x256 region from source (0,0 -> 256,256) to dest (0,0 -> 256,256)
    glBlitFramebuffer(
        0, 0, width, height,          // Source rectangle: srcX0, srcY0, srcX1, srcY1
        0, 0, width, height,          // Destination rectangle: dstX0, dstY0, dstX1, dstY1
        GL_COLOR_BUFFER_BIT,          // Buffers to copy (Color, Depth, or Stencil)
        GL_NEAREST                    // Interpolation filter (GL_NEAREST or GL_LINEAR)
        );

    // 4. Unbind framebuffers to restore default state
    glBindFramebuffer(GL_FRAMEBUFFER, 0);
}

struct PBOUploader {

    GLuint pbos[2] = { 0, 0 };
    int index = 0;
    const GLsizeiptr dataSize = 256 * 256 * 4; // 262,144 bytes

    void init() {
        glGenBuffers(2, pbos);
        for (int i = 0; i < 2; ++i) {
            glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[i]);
            glBufferData(GL_PIXEL_UNPACK_BUFFER, dataSize, nullptr, GL_STREAM_DRAW);
        }
        glBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);
    }

    void updateAndBlit(GLuint textureID, GLuint srcFBO, void (*fillPixels)(GLubyte*)) {

        int nextIndex = (index + 1) % 2;

        // 1. Copy pixels from the PREVIOUS frame's PBO into the texture via DMA
        glBindTexture(GL_TEXTURE_2D, textureID);
        glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[index]);
        glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, 256, 256, GL_RGBA, GL_UNSIGNED_BYTE, 0);

        // 2. Orphan and map the NEXT PBO so the CPU can write directly to it
        glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[nextIndex]);
        glBufferData(GL_PIXEL_UNPACK_BUFFER, dataSize, nullptr, GL_STREAM_DRAW);

        GLubyte* ptr = (GLubyte*)glMapBuffer(GL_PIXEL_UNPACK_BUFFER, GL_WRITE_ONLY);
        if (ptr) {
            fillPixels(ptr); // Write your 256x256 RGBA data directly into mapped memory
            glUnmapBuffer(GL_PIXEL_UNPACK_BUFFER);
        }

        glBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);
        glBindTexture(GL_TEXTURE_2D, 0);

        // 3. Blit the updated FBO to screen
        blit256Buffer(srcFBO, 0);

        // Swap PBO indices for the next frame
        index = nextIndex;
    }

    void cleanup() {
        glDeleteBuffers(2, pbos);
    }
};

// 1. Define a function that writes 256x256 RGBA pixels directly into the mapped GPU pointer
void generateAnimatedPixels(GLubyte* dstPtr) {

    static int animCounter = 0;
    static int frameCounter = 0;
    frameCounter++;
    if (frameCounter % 10 == 0) {
        animCounter++;
    }

    const int width = 256;
    const int height = 256;

    for (int y = 0; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            int index = (y * width + x) * 4;

            // Create a moving color pattern
            dstPtr[index + 0] = static_cast<GLubyte>((x + animCounter) % 256); // Red
            dstPtr[index + 1] = static_cast<GLubyte>((y + animCounter) % 256); // Green
            dstPtr[index + 2] = 128;                                            // Blue
            dstPtr[index + 3] = 255;                                            // Alpha
        }
    }
}

void generateFirePixels(GLubyte* dstPtr) {
    constexpr int width = 256;
    constexpr int height = 256;

    // Persistent state kept across frames
    static std::vector<uint8_t> heatBuffer(width * height, 0);
    static uint32_t palette[256];
    static bool initialized = false;

    // 1. One-time initialization of the color palette and bottom fire pit
    if (!initialized) {
        for (int i = 0; i < 256; ++i) {
            uint8_t r = 0, g = 0, b = 0, a = 255;

            if (i < 64) {
                r = i * 4;
            }
            else if (i < 128) {
                r = 255;
                g = (i - 64) * 4;
            }
            else if (i < 192) {
                r = 255;
                g = 255;
                b = (i - 128) * 4;
            }
            else {
                r = 255;
                g = 255;
                b = 255;
            }

            palette[i] = (a << 24) | (b << 16) | (g << 8) | r;
        }

        for (int x = 0; x < width; ++x) {
            heatBuffer[x] = 255;
        }

        initialized = true;
    }

    // 2. Flicker the bottom heat source (y = 0 in OpenGL)
    for (int x = 0; x < width; ++x) {
        heatBuffer[x] = (rand() % 10 < 8) ? 255 : 180;
    }

    // 3. Propagate heat upward with cooling and wind drift
    for (int y = 1; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            int srcIndex = (y - 1) * width + x;
            uint8_t heat = heatBuffer[srcIndex];

            if (heat == 0) {
                heatBuffer[y * width + x] = 0;
            }
            else {
                uint8_t decay = rand() % 3;
                int wind = (rand() % 3) - 1;
                int dstX = std::clamp(x + wind, 0, width - 1);
                //int dstX = clamp(x + wind, 0, width - 1);
                //int dstX = std::max(std::min(x + wind, width - 1), 0);

                uint8_t newHeat = (heat > decay) ? (heat - decay) : 0;
                heatBuffer[y * width + dstX] = newHeat;
            }
        }
    }

    // 4. Write RGBA pixels sequentially into the mapped PBO pointer
    uint32_t* rgbaOut = reinterpret_cast<uint32_t*>(dstPtr);
    for (int i = 0; i < width * height; ++i) {
        rgbaOut[i] = palette[heatBuffer[i]];
    }
}

// WinMain

int WINAPI WinMain(HINSTANCE hInstance, HINSTANCE hPrevInstance, LPSTR lpCmdLine, int iCmdShow)
{
    WNDCLASS wc;
    HWND hWnd;
    HDC hDC;
    HGLRC hRC;
    MSG msg;
    BOOL quit = FALSE;
    float theta = 0.0f;

    // register window class
    wc.style = CS_OWNDC;
    wc.lpfnWndProc = WndProc;
    wc.cbClsExtra = 0;
    wc.cbWndExtra = 0;
    wc.hInstance = hInstance;
    wc.hIcon = LoadIcon(NULL, IDI_APPLICATION);
    wc.hCursor = LoadCursor(NULL, IDC_ARROW);
    wc.hbrBackground = (HBRUSH)GetStockObject(BLACK_BRUSH);
    wc.lpszMenuName = NULL;
    wc.lpszClassName = L"GLSample";
    RegisterClass(&wc);

    // create main window
    hWnd = CreateWindow(
        L"GLSample",
        L"OpenGL Sample",
        WS_CAPTION | WS_POPUPWINDOW | WS_VISIBLE,
        0, 0, 256, 256,
        NULL, NULL, hInstance, NULL);

    // enable OpenGL for the window
    EnableOpenGL(hWnd, &hDC, &hRC);

    // 2. Initialize GLEW (MUST happen after glfwMakeContextCurrent)
    glewExperimental = GL_TRUE;
    if (glewInit() != GLEW_OK) {
        //std::cerr << "Failed to initialize GLEW\n";
        //glfwTerminate();
        return -1;
    }

    //GLuint fboId = 0;
    //glGenFramebuffers(1, &fboId);
    //std::cout << "FBO: %d" << fboId << std::endl;

    //glBindFramebuffer(GL_READ_FRAMEBUFFER, fboId);
    //glFramebufferTexture2D(GL_READ_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, texId, 0);

    // Initialization (call once before your render loop)
    SampleFramebuffer src = createSample256FBO();

    //int counter = 1;
    //int iteration_counter = 0;

    PBOUploader uploader;
    uploader.init();

    // Instead of using the FireEffect struct, the AI was
    // asked to put the code into a function which is called
    // instead of using the FireEffect struct
    //FireEffect fire;

    // program main loop
    while (!quit)
    {
        // check for messages
        if (PeekMessage(&msg, NULL, 0, 0, PM_REMOVE))
        {
            // handle or dispatch messages
            if (msg.message == WM_QUIT)
            {
                quit = TRUE;
            }
            else
            {
                TranslateMessage(&msg);
                DispatchMessage(&msg);
            }
        }
        else
        {
            // OpenGL animation code goes here

            glClearColor(0.0f, 0.0f, 0.0f, 0.0f);
            glClear(GL_COLOR_BUFFER_BIT);

            const GLsizei width = 256;
            const GLsizei height = 256;



            // Uploads previous PBO to src.colorTex, fills next PBO via callback, and blits src.fbo

            // provide code which fills the framebuffer with test data
            //uploader.updateAndBlit(src.colorTex, src.fbo, generateAnimatedPixels);
            uploader.updateAndBlit(src.colorTex, src.fbo, generateFirePixels);

            //uploader.updateAndBlit(src.colorTex, src.fbo, [&](GLubyte* dstPtr) {
            //    fire.generatePixels(dstPtr);
            //});

            //glPushMatrix();
            //glRotatef(theta, 0.0f, 0.0f, 1.0f);
            //glBegin(GL_TRIANGLES);
            //glColor3f(1.0f, 0.0f, 0.0f); glVertex2f(0.0f, 1.0f);
            //glColor3f(0.0f, 1.0f, 0.0f); glVertex2f(0.87f, -0.5f);
            //glColor3f(0.0f, 0.0f, 1.0f); glVertex2f(-0.87f, -0.5f);
            //glEnd();
            //glPopMatrix();

            SwapBuffers(hDC);

            theta += 0.01f;
        }
    }

    uploader.cleanup();

    // shutdown OpenGL
    DisableOpenGL(hWnd, hDC, hRC);

    // destroy the window explicitly
    DestroyWindow(hWnd);

    //glfwTerminate();

    return msg.wParam;
}

// Window Procedure
LRESULT CALLBACK WndProc(HWND hWnd, UINT message, WPARAM wParam, LPARAM lParam)
{
    switch (message)
    {
    case WM_CREATE:
        return 0;

    case WM_CLOSE:
        PostQuitMessage(0);
        return 0;

    case WM_DESTROY:
        return 0;

    case WM_KEYDOWN:
        switch (wParam)
        {

        case VK_ESCAPE:
            PostQuitMessage(0);
            return 0;

        }
        return 0;

    default:
        return DefWindowProc(hWnd, message, wParam, lParam);
    }
}

// Enable OpenGL
void EnableOpenGL(HWND hWnd, HDC* hDC, HGLRC* hRC)
{
    PIXELFORMATDESCRIPTOR pfd;
    int format;

    // get the device context (DC)
    *hDC = GetDC(hWnd);

    // set the pixel format for the DC
    ZeroMemory(&pfd, sizeof(pfd));
    pfd.nSize = sizeof(pfd);
    pfd.nVersion = 1;
    pfd.dwFlags = PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER;
    pfd.iPixelType = PFD_TYPE_RGBA;
    pfd.cColorBits = 24;
    pfd.cDepthBits = 16;
    pfd.iLayerType = PFD_MAIN_PLANE;
    format = ChoosePixelFormat(*hDC, &pfd);
    SetPixelFormat(*hDC, format, &pfd);

    // create and enable the render context (RC)
    *hRC = wglCreateContext(*hDC);
    wglMakeCurrent(*hDC, *hRC);
}

// Disable OpenGL
void DisableOpenGL(HWND hWnd, HDC hDC, HGLRC hRC)
{
    wglMakeCurrent(NULL, NULL);
    wglDeleteContext(hRC);
    ReleaseDC(hWnd, hDC);
}
*/

int main() {
    return 0;
}

/*
Question: glBlitFramebuffer() example for 256 256 pixel buffer

AI answer:
To copy a 256 x 256 pixel buffer using glBlitFramebuffer(), you must bind the source framebuffer to GL_READ_FRAMEBUFFER, bind the destination framebuffer to GL_DRAW_FRAMEBUFFER, and specify matching source and destination coordinates.
The glBlitFramebuffer function transfers a block of pixels from one framebuffer to another, optionally scaling or filtering them during the copy.

Complete C++ / OpenGL Example

This example copies the color buffer from an offscreen framebuffer(srcFBO) directly into the default window framebuffer(0) at the bottom - left corner(0, 0).
cpp
#include <GL/glew.h> // Or your preferred OpenGL loader (e.g., glad)

void blit256Buffer(GLuint srcFBO, GLuint dstFBO = 0) {
    const GLint width = 256;
    const GLint height = 256;

    // 1. Bind the source FBO for reading and the destination FBO for drawing
    glBindFramebuffer(GL_READ_FRAMEBUFFER, srcFBO);
    glBindFramebuffer(GL_DRAW_FRAMEBUFFER, dstFBO);

    // 2. Specify which color attachment to read from and draw to
    glReadBuffer(GL_COLOR_ATTACHMENT0);
    glDrawBuffer(dstFBO == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0);

    // 3. Copy the 256x256 region from source (0,0 -> 256,256) to dest (0,0 -> 256,256)
    glBlitFramebuffer(
        0, 0, width, height,          // Source rectangle: srcX0, srcY0, srcX1, srcY1
        0, 0, width, height,          // Destination rectangle: dstX0, dstY0, dstX1, dstY1
        GL_COLOR_BUFFER_BIT,          // Buffers to copy (Color, Depth, or Stencil)
        GL_NEAREST                    // Interpolation filter (GL_NEAREST or GL_LINEAR)
    );

    // 4. Unbind framebuffers to restore default state
    glBindFramebuffer(GL_FRAMEBUFFER, 0);
}
Verwende Code mit Vorsicht.

Key Function Parameters

* Source Coordinates(0, 0, 256, 256) : Defines the bottom - left(0, 0) and top - right(256, 256) corners of the region to read from.
* Destination Coordinates(0, 0, 256, 256) : Defines where the pixels land in the target buffer.Changing these dimensions will automatically stretch or shrink the image.
* Mask(GL_COLOR_BUFFER_BIT) : Specifies which buffers to transfer.You can combine GL_COLOR_BUFFER_BIT, GL_DEPTH_BUFFER_BIT, and GL_STENCIL_BUFFER_BIT using the bitwise OR(| ) operator.
* Filter(GL_NEAREST) : Determines how pixels are sampled if the source and destination sizes differ.For a 1 : 1 copy of 256 x 256 pixels, GL_NEAREST is standard and fastest.

Common Pitfalls to Avoid

* Depth / Stencil Filtering : If you include GL_DEPTH_BUFFER_BIT or GL_STENCIL_BUFFER_BIT in the mask, the filter parameter must be set to GL_NEAREST, or OpenGL will generate a GL_INVALID_OPERATION error.
* Multisampled Buffers(MSAA) : If your source FBO is multisampled, the source and destination rectangles must have the exact same dimensions(256 x 256), and you must use GL_NEAREST filtering to resolve it into a standard FBO.
* Vertical Flipping : OpenGL's origin (0, 0) is at the bottom-left. If your image appears upside down, swap dstY0 and dstY1 (e.g., 0, height, width, 0) to flip it vertically during the blit.
If you'd like to tailor this snippet further, let me know:
* Whether you are blitting multisampled(MSAA) buffers or depth / stencil attachments
* Your OpenGL version(e.g., OpenGL 3.3, OpenGL 4.5 DSA with glBlitNamedFramebuffer, or OpenGL ES 3.0)
I can adjust the setup code or show how to initialize the 256 x 256 source FBO.
*/

/*
Question: Please extend the example by creation of the source freamebuffer with sample pixel data

AI Answer:
To create a 256 x 256 source framebuffer populated with sample pixel data, you need to allocate a 256 x 256 RGBA texture, upload a raw byte array to it, and attach it to a newly generated Framebuffer Object (FBO).

Complete C++ / OpenGL Example

This complete example generates a procedural 256 x 256 checkerboard pattern in CPU memory, uploads it to an offscreen FBO, and blits it onto the main screen.
cpp
#include <GL/glew.h> // Or your preferred OpenGL loader (e.g., glad)
#include <vector>
#include <iostream>

// Helper struct to hold our FBO and its backing texture
struct SampleFramebuffer {
    GLuint fbo = 0;
    GLuint colorTex = 0;
};

// 1. Creates a 256x256 FBO filled with a red/blue checkerboard pattern
SampleFramebuffer createSample256FBO() {
    const GLsizei width = 256;
    const GLsizei height = 256;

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

    SampleFramebuffer result;

    // Create and populate the 256x256 texture
    glGenTextures(1, &result.colorTex);
    glBindTexture(GL_TEXTURE_2D, result.colorTex);
    glTexImage2D(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels.data()
    );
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
    return result;
}

// 2. Blits the 256x256 source FBO into the destination FBO (0 = default screen)
void blit256Buffer(GLuint srcFBO, GLuint dstFBO = 0) {
    const GLint width = 256;
    const GLint height = 256;

    glBindFramebuffer(GL_READ_FRAMEBUFFER, srcFBO);
    glBindFramebuffer(GL_DRAW_FRAMEBUFFER, dstFBO);

    glReadBuffer(GL_COLOR_ATTACHMENT0);
    glDrawBuffer(dstFBO == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0);

    glBlitFramebuffer(
        0, 0, width, height,
        0, 0, width, height,
        GL_COLOR_BUFFER_BIT,
        GL_NEAREST
    );

    glBindFramebuffer(GL_FRAMEBUFFER, 0);
}

// 3. Example usage inside your render loop and cleanup
void runExample() {
    // Initialization (call once before your render loop)
    SampleFramebuffer src = createSample256FBO();

    // Inside your render loop (every frame)
    glClear(GL_COLOR_BUFFER_BIT);
    blit256Buffer(src.fbo, 0);

    // Cleanup (call when shutting down)
    glDeleteFramebuffers(1, &src.fbo);
    glDeleteTextures(1, &src.colorTex);
}
Verwende Code mit Vorsicht.

How the Setup Works

* Pixel Data Layout (std::vector<GLubyte>): Each pixel uses 4 bytes (GL_RGBA + GL_UNSIGNED_BYTE), making the total buffer size 256 x 256 x 4 = 262,144 bytes.
* Texture Allocation (glTexImage2D): Uploading the raw pixel array directly into GL_RGBA8 initializes the GPU memory without needing a separate rendering pass.
* Framebuffer Attachment (glFramebufferTexture2D): Links the texture to GL_COLOR_ATTACHMENT0 so glReadBuffer can read from it during the blit.
* Completeness Check (glCheckFramebufferStatus): Verifies that the attachment dimensions and formats are valid before attempting to read or draw.
If you'd like to expand this further, I can show you how to modernize the setup using OpenGL 4.5 Direct State Access (DSA) (glCreateFramebuffers and glBlitNamedFramebuffer) to avoid global binding calls. Would that be helpful?

*/

/*
Question: what if i need to update the pixel data every frame? what is an efficient way to do it?

AI Answer:

For a small 256 x 256 RGBA8 buffer(256 KB per frame), I recommend using glTexSubImage2D() with buffer orphaning(glTexImage2D with nullptr), or upgrading to a double - buffered Pixel Buffer Object(PBO) if you want completely asynchronous, zero - stall transfers.
Because 256 KB is relatively small for modern PCIe buses, glTexSubImage2D is very fast on its own.However, overwriting a texture that the GPU is still reading from the previous frame can cause a pipeline stall.

Option 1: Texture Orphaning + glTexSubImage2D(Recommended for Simplicity)

Calling glTexImage2D with nullptr before uploading tells the OpenGL driver to allocate a fresh block of memory and discard the old one once the GPU finishes reading it.This avoids synchronization stalls without complex buffer management.
cpp
void updateTextureSimple(GLuint textureID, const std::vector<GLubyte>&newPixels) {
    const GLsizei width = 256;
    const GLsizei height = 256;

    glBindTexture(GL_TEXTURE_2D, textureID);

    // 1. Orphan the old texture storage to prevent GPU-CPU sync stalls
    glTexImage2D(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, nullptr
    );

    // 2. Upload the new 256x256 pixel data into the fresh storage
    glTexSubImage2D(
        GL_TEXTURE_2D, 0, 0, 0, width, height,
        GL_RGBA, GL_UNSIGNED_BYTE, newPixels.data()
    );

    glBindTexture(GL_TEXTURE_2D, 0);
}
Verwende Code mit Vorsicht.

Option 2: Double - Buffered PBOs(Best for Maximum Throughput)

If your CPU generates pixel data every frame and you want Direct Memory Access(DMA) transfers without blocking the CPU thread, use two Pixel Buffer Objects(GL_PIXEL_UNPACK_BUFFER) in a ping - pong pattern.While the GPU reads from PBO A, the CPU writes the next frame into PBO B.
cpp
struct PBOUploader {
    GLuint pbos[2] = { 0, 0 };
    int index = 0;
    const GLsizeiptr dataSize = 256 * 256 * 4; // 262,144 bytes

    void init() {
        glGenBuffers(2, pbos);
        for (int i = 0; i < 2; ++i) {
            glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[i]);
            glBufferData(GL_PIXEL_UNPACK_BUFFER, dataSize, nullptr, GL_STREAM_DRAW);
        }
        glBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);
    }

    void updateAndBlit(GLuint textureID, GLuint srcFBO, void (*fillPixels)(GLubyte*)) {
        int nextIndex = (index + 1) % 2;

        // 1. Copy pixels from the PREVIOUS frame's PBO into the texture via DMA
        glBindTexture(GL_TEXTURE_2D, textureID);
        glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[index]);
        glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, 256, 256, GL_RGBA, GL_UNSIGNED_BYTE, 0);

        // 2. Orphan and map the NEXT PBO so the CPU can write directly to it
        glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[nextIndex]);
        glBufferData(GL_PIXEL_UNPACK_BUFFER, dataSize, nullptr, GL_STREAM_DRAW);

        GLubyte* ptr = (GLubyte*)glMapBuffer(GL_PIXEL_UNPACK_BUFFER, GL_WRITE_ONLY);
        if (ptr) {
            fillPixels(ptr); // Write your 256x256 RGBA data directly into mapped memory
            glUnmapBuffer(GL_PIXEL_UNPACK_BUFFER);
        }

        glBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);
        glBindTexture(GL_TEXTURE_2D, 0);

        // 3. Blit the updated FBO to screen
        blit256Buffer(srcFBO, 0);

        // Swap PBO indices for the next frame
        index = nextIndex;
    }

    void cleanup() {
        glDeleteBuffers(2, pbos);
    }
};
Verwende Code mit Vorsicht.

Comparison of Approaches


Approach    Latency    Implementation Effort    Best Use Case
glTexSubImage2D + Orphaning    0 frames(immediate)    Low(10 lines of code)    Small buffers(like 256 x 256) where simplicity matters.
Double - Buffered PBOs    1 frame delay    Medium(manages 2 buffers)    High - FPS apps, video streaming, or larger resolutions(1080p + ).
Persistent Mapped Buffers(GL 4.4 + )    0-1 frames    High(requires glFenceSync)    Ultra - low overhead engines needing zero driver calls per frame.


Performance Tips for Per - Frame Uploads

* Match Internal and External Formats : Keep both the internal format(GL_RGBA8) and pixel format(GL_RGBA / GL_UNSIGNED_BYTE) aligned.Using GL_RGB(3 bytes per pixel) often forces the driver to convert pixels on the CPU to 4 - byte alignment, which slows down uploads.
* Avoid glTexImage2D with Data Every Frame : Calling glTexImage2D with actual pixel data reallocates memory every frame.Always use glTexSubImage2D to reuse existing storage, using glTexImage2D(..., nullptr) only for orphaning.
* Skip the FBO if Possible : If you are only drawing a 2D pixel buffer onto the screen without rendering 3D geometry into it, you can also draw a fullscreen triangle / quad sampling the texture directly instead of attaching it to an FBO and blitting.
If you'd like to optimize this for your exact setup, let me know:
* How your pixel data is generated(CPU software renderer, video decoder, or compute shader ? )
* Whether 1 frame of latency is acceptable for your application
I can tailor the synchronization or show you how to use persistent mapped buffers in OpenGL 4.4 + .

*/

/*
Question: where do I get the first parameter to updateTextureSimple() from?

AI Answer:
The first parameter to updateTextureSimple()-textureID-comes from the colorTex member of the SampleFramebuffer struct returned by createSample256FBO() in the earlier example.
When you attach a texture to a Framebuffer Object(FBO), OpenGL links them by reference.Updating the texture automatically updates the contents of the FBO, so you do not need to re - attach it every frame.

Complete Render Loop Example

Here is how createSample256FBO(), updateTextureSimple(), and blit256Buffer() fit together in your main program :
cpp
void runDynamicExample() {
    // 1. Initialization (run once before your loop)
    SampleFramebuffer src = createSample256FBO();
    std::vector<GLubyte> dynamicPixels(256 * 256 * 4);

    // 2. Render loop (runs every frame)
    while (!windowShouldClose) {
        // Modify dynamicPixels with your new frame's colors here...

        // Pass src.colorTex as the first parameter to update the texture
        updateTextureSimple(src.colorTex, dynamicPixels);

        // Blit the updated FBO (src.fbo) onto the screen
        glClear(GL_COLOR_BUFFER_BIT);
        blit256Buffer(src.fbo, 0);

        swapBuffers();
    }

    // 3. Cleanup (run once on exit)
    glDeleteFramebuffers(1, &src.fbo);
    glDeleteTextures(1, &src.colorTex);
}
Verwende Code mit Vorsicht.

How the Handles Connect

* src.colorTex(Texture ID) : Identifies the actual pixel storage in GPU memory.You pass this to updateTextureSimple() to upload new image data.
* src.fbo(Framebuffer ID) : Acts as a container pointing to src.colorTex.You pass this to blit256Buffer() so OpenGL knows which framebuffer to copy from.
If you are organizing this into a C++ class, I can show you how to wrap fbo, colorTex, and the pixel buffer into a clean RAII helper class that handles initialization, updates, and cleanup automatically.Would that be useful ?

*/

/*
Q: how do I use PBOUploader

AI Answer:
To use PBOUploader, initialize it once alongside your SampleFramebuffer, write a callback function(or lambda) that fills the raw pixel pointer, and call updateAndBlit() every frame inside your render loop.
Because PBOUploader uses a ping - pong(double - buffered) design, the first frame will display whatever initial pixels were in src.colorTex while PBO 0 is being filled, and every subsequent frame will display the pixels generated on the previous frame.

Complete Working Example

Here is how to wire SampleFramebuffer and PBOUploader together in a complete lifecycle :
cpp
#include <GL/glew.h>
#include <vector>
#include <cmath>

// 1. Define a function that writes 256x256 RGBA pixels directly into the mapped GPU pointer
void generateAnimatedPixels(GLubyte * dstPtr) {
    static int frameCounter = 0;
    frameCounter++;

    const int width = 256;
    const int height = 256;

    for (int y = 0; y < height; ++y) {
        for (int x = 0; x < width; ++x) {
            int index = (y * width + x) * 4;

            // Create a moving color pattern
            dstPtr[index + 0] = static_cast<GLubyte>((x + frameCounter) % 256); // Red
            dstPtr[index + 1] = static_cast<GLubyte>((y + frameCounter) % 256); // Green
            dstPtr[index + 2] = 128;                                            // Blue
            dstPtr[index + 3] = 255;                                            // Alpha
        }
    }
}

void runPBORenderLoop() {
    // 2. Initialization (call once before the render loop)
    SampleFramebuffer src = createSample256FBO();

    PBOUploader uploader;
    uploader.init();

    // 3. Render Loop (runs every frame)
    while (!windowShouldClose) {
        glClear(GL_COLOR_BUFFER_BIT);

        // Uploads previous PBO to src.colorTex, fills next PBO via callback, and blits src.fbo
        uploader.updateAndBlit(src.colorTex, src.fbo, generateAnimatedPixels);

        swapBuffers();
    }

    // 4. Cleanup (call once on shutdown)
    uploader.cleanup();
    glDeleteFramebuffers(1, &src.fbo);
    glDeleteTextures(1, &src.colorTex);
}
Verwende Code mit Vorsicht.

Passing State or Class Members(Using std::function)

In the earlier snippet, updateAndBlit used a plain C - style function pointer(void (*fillPixels)(GLubyte*)), which cannot capture local variables or class members.If your pixel generator needs access to variables in your class or main loop, change the parameter type to std::function<void(GLubyte*)> :
    cpp
#include <functional>

    // Update the signature inside PBOUploader:
    void updateAndBlit(GLuint textureID, GLuint srcFBO, std::function<void(GLubyte*)> fillPixels) {
    // ... exact same implementation ...
}
Verwende Code mit Vorsicht.
With std::function, you can pass a C++ lambda directly inside your render loop and capture local variables by reference :
cpp
float elapsedTime = 0.0f;

while (!windowShouldClose) {
    elapsedTime += 0.016f;
    glClear(GL_COLOR_BUFFER_BIT);

    // Pass a lambda that captures 'elapsedTime'
    uploader.updateAndBlit(src.colorTex, src.fbo, [&](GLubyte* dstPtr) {
        for (int i = 0; i < 256 * 256 * 4; i += 4) {
            dstPtr[i + 0] = static_cast<GLubyte>(std::sin(elapsedTime) * 127 + 128);
            dstPtr[i + 1] = 0;
            dstPtr[i + 2] = 255;
            dstPtr[i + 3] = 255;
        }
        });

    swapBuffers();
}
Verwende Code mit Vorsicht.

Important Details to Keep in Mind

* Pre - fill PBO 0 on Startup(Optional) : On the very first frame(frame 0), pbos[0] contains uninitialized memory until it gets overwritten.To avoid a single flash of garbage pixels on startup, call glBufferData(GL_PIXEL_UNPACK_BUFFER, dataSize, initialPixels.data(), GL_STREAM_DRAW) for pbos[0] inside init().
* Write Sequentially to dstPtr : Mapped PBO memory often resides in uncached write - combined memory.Write to dstPtr sequentially from start to finish and avoid reading values back from dstPtr(e.g., avoid dstPtr[i] += 10), as reading from write - combined memory is very slow.
If you want to eliminate the 1 - frame startup flash or inspect how to safely read / modify existing pixel data before uploading, let me know and I can show you how to pre - populate the initial PBO or use a staging buffer.
*/


//
// GLSAMPLE.CPP
//  by Blaine Hodge
//



/*
struct FireEffect {
    static constexpr int width = 256;
    static constexpr int height = 256;

    // CPU-side heat buffer (0 = cold/black, 255 = white-hot)
    std::vector<uint8_t> heatBuffer;
    // 256-entry RGBA lookup table
    uint32_t palette[256];

    FireEffect() : heatBuffer(width* height, 0) {
        buildPalette();
        igniteBottomRow();
    }

    // 1. Create a color gradient: Black -> Dark Red -> Orange -> Yellow -> White
    void buildPalette() {
        for (int i = 0; i < 256; ++i) {
            uint8_t r = 0, g = 0, b = 0, a = 255;

            if (i < 64) {
                r = i * 4;
            }
            else if (i < 128) {
                r = 255;
                g = (i - 64) * 4;
            }
            else if (i < 192) {
                r = 255;
                g = 255;
                b = (i - 128) * 4;
            }
            else {
                r = 255;
                g = 255;
                b = 255;
            }

            // Pack into RGBA byte order (little-endian)
            palette[i] = (a << 24) | (b << 16) | (g << 8) | r;
        }
    }

    // 2. Set the bottom row (y = 0 in OpenGL) as the continuous heat source
    void igniteBottomRow() {
        for (int x = 0; x < width; ++x) {
            heatBuffer[x] = 255;
        }
    }

    // 3. Propagate heat upward and write RGBA colors sequentially to the PBO
    void generatePixels(GLubyte* dstPtr) {
        // Randomly flicker the bottom heat source slightly for organic flames
        for (int x = 0; x < width; ++x) {
            heatBuffer[x] = (rand() % 10 < 8) ? 255 : 180;
        }

        // Propagate heat upward from row y = 1 to height - 1
        // Note: OpenGL textures have y = 0 at the bottom, so heat moves from y-1 to y
        for (int y = 1; y < height; ++y) {
            for (int x = 0; x < width; ++x) {
                int srcIndex = (y - 1) * width + x;
                uint8_t heat = heatBuffer[srcIndex];

                if (heat == 0) {
                    heatBuffer[y * width + x] = 0;
                }
                else {
                    // Random cooling factor (0 to 2) controls flame height
                    uint8_t decay = rand() % 3;
                    // Slight horizontal wind drift (-1, 0, or +1)
                    int wind = (rand() % 3) - 1;
                    int dstX = std::clamp(x + wind, 0, width - 1);

                    uint8_t newHeat = (heat > decay) ? (heat - decay) : 0;
                    heatBuffer[y * width + dstX] = newHeat;
                }
            }
        }

        // Convert the 8-bit heat values into 32-bit RGBA pixels in the mapped PBO
        uint32_t* rgbaOut = reinterpret_cast<uint32_t*>(dstPtr);
        for (int i = 0; i < width * height; ++i) {
            rgbaOut[i] = palette[heatBuffer[i]];
        }
    }
};*/

//template <typename T>
//constexpr const T& clamp(const T& v, const T& lo, const T& hi) {
//    return std::max(lo, std::min(v, hi));
//}

//template<typename T>
//T clamp(T val, T mn, T mx) {
//    return std::max(std::min(val, mx), mn);
//}

/*
            iteration_counter++;
            if (iteration_counter == 100) {
                iteration_counter = 0;

                counter++;
                if (counter == 32) {
                    counter = 1;
                }
            }

            // Generate 256x256 RGBA8 sample pixel data on the CPU
            std::vector<GLubyte> pixels(width * height * 4);
            for (int y = 0; y < height; ++y) {
                for (int x = 0; x < width; ++x) {

                    int index = (y * width + x) * 4;

                    int divisor = 1 * counter;

                    // Create 32x32 pixel checker squares
                    bool isEven = ((x / divisor) + (y / divisor)) % 2 == 0;

                    pixels[index + 0] = isEven ? 255 : 0;   // Red
                    pixels[index + 1] = 0;                  // Green
                    pixels[index + 2] = isEven ? 0 : 255;   // Blue
                    pixels[index + 3] = 255;                // Alpha
                }
            }

            updateTextureSimple(src.colorTex, pixels);
            blit256Buffer(src.fbo, 0);
            */