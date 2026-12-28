// res\C\samples\opengl\blit_sample_1.c

#include <windows.h>
#include <glew.h>

LRESULT WndProc(HWND hWnd, UINT message, WPARAM wParam, LPARAM lParam);
void EnableOpenGL(HWND hWnd, HDC* hDC, HGLRC* hRC);
void DisableOpenGL(HWND hWnd, HDC hDC, HGLRC hRC);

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

    /*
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

int main() {
    return 0;
}