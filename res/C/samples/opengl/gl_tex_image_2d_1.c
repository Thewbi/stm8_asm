// res\C\samples\opengl\gl_tex_image_2d_1.c

//#include <gl.h>
//#include <glew.h>

// void GLAPIENTRY glTexImage2D (
//  GLenum target,
//  GLint level,
//  GLint internalformat,
//  GLsizei width,
//  GLsizei height,
//  GLint border,
//  GLenum format,
//  GLenum type,
//  const void *pixels
// );

// 100 * 100 * 4 = 40000
#define ARRAY_ELEMENTS 40000

#define GL_TEXTURE_2D 0x0DE1
#define GL_RGBA8 0x8058
#define GL_RGBA 0x1908
#define GL_UNSIGNED_BYTE 0x1401

typedef unsigned int GLenum;
typedef int GLint;
typedef int GLsizei;

void glTexImage2D (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border, GLenum format, GLenum type, const void *pixels);

int main() {

    int width = 100;
    int height = 100;

    // C-array for 100x100 pixels with 4 channels (R, G, B, A)
    unsigned char pixels[ARRAY_ELEMENTS];

    // Fill with a visible red and white checkerboard pattern
    int y;
    int x;
    for (y = 0; y < height; ++y) {
        for (x = 0; x < width; ++x) {
            int index = (y * width + x) * 4;
            int isWhite = ((x / 10) + (y / 10)) % 2 == 0;
            pixels[index + 0] = 255;                  // Red
            pixels[index + 1] = isWhite ? 255 : 0;    // Green
            pixels[index + 2] = isWhite ? 255 : 0;    // Blue
            pixels[index + 3] = 255;                  // Alpha (fully opaque)
        }
    }

    glTexImage2D(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );

    return 0;
}