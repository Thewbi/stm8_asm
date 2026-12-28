// res\C\samples\opengl\gl_bind_texture_0.c

#include <gl.h>
#include <glew.h>

struct SampleFramebuffer {
    GLuint fbo;
    GLuint colorTex;
};

int main() {

    struct SampleFramebuffer result;

    glBindTexture(GL_TEXTURE_2D, result.colorTex);

    return 0;
}