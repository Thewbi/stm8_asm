// res\C\samples\opengl\gl_tex_image_2d_0.c

#include <gl.h>
#include <glew.h>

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

int main() {

    GLsizei width = 100;
    GLsizei height = 100;

    // C-array for 100x100 pixels with 4 channels (R, G, B, A)
    GLubyte pixels[width * height * 4];

    //// Fill with a visible red and white checkerboard pattern
    //int y;
    //int x;
    //for (y = 0; y < height; ++y) {
    //    for (x = 0; x < width; ++x) {
    //        int index = (y * width + x) * 4;
    //        bool isWhite = ((x / 10) + (y / 10)) % 2 == 0;
    //        pixels[index + 0] = 255;                  // Red
    //        pixels[index + 1] = isWhite ? 255 : 0;    // Green
    //        pixels[index + 2] = isWhite ? 255 : 0;    // Blue
    //        pixels[index + 3] = 255;                  // Alpha (fully opaque)
    //    }
    //}

    glTexImage2D(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );

    return 0;
}