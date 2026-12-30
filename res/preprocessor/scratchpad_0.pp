// res\C\samples\opengl\gl_tex_image_2d_2.c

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

// target. 0x0DE1 == 3553dec
#define GL_TEXTURE_2D 0x0DE1

// internalformat. 0x8058 == 32856dec
#define GL_RGBA8 0x8058

// param 7 - format. 0x1908 == 6408dec
#define GL_RGBA 0x1908

// param 8 - type. 0x1401 == 5121dec
#define GL_UNSIGNED_BYTE 0x1401

typedef unsigned int GLenum;
typedef int GLint;
typedef int GLsizei;

GLenum glTexImage2D_target (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    return target;
}

GLint glTexImage2D_level (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    return level;
}

GLint glTexImage2D_internalformat (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    return internalformat;
}

GLsizei glTexImage2D_width (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    return width;
}

GLsizei glTexImage2D_height (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    return height;
}

GLint glTexImage2D_border (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    return border;
}

GLenum glTexImage2D_format (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    return format;
}

GLenum glTexImage2D_type (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    return type;
}

int glTexImage2D_pixels (GLenum target, GLint level, GLint internalformat,
    GLsizei width, GLsizei height, GLint border,
    GLenum format, GLenum type, const void *pixels)
{
    //return pixels[0];
    //int value = pixels[0];
    return 0;
}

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

    GLenum target = glTexImage2D_target(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (target != GL_TEXTURE_2D) {
        return GL_TEXTURE_2D;
    }

    GLint level = glTexImage2D_level(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (level != 0) {
        return level;
    }

    GLint internalformat = glTexImage2D_internalformat(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (internalformat != GL_RGBA8) {
        return internalformat;
    }

    GLsizei width_result = glTexImage2D_width(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (width_result != width) {
        return width_result;
    }

    GLsizei height_result = glTexImage2D_height(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (height_result != height) {
        return height_result;
    }

    GLint border = glTexImage2D_border(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (border != 0) {
        return border;
    }

    GLenum format = glTexImage2D_format(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (format != GL_RGBA) {
        return format;
    }

    GLenum type = glTexImage2D_type(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (type != GL_UNSIGNED_BYTE) {
        return type;
    }
/*
    int glTexImage2D_pixels(
        GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );
    if (internalformat != GL_RGBA8) {
        return internalformat;
    }
*/
    return 0;
}