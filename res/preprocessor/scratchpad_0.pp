// res\C\samples\opengl\gl_gen_textures_0.c

#include <windows.h>
#include <glew.h>

struct SampleFramebuffer {
    GLuint fbo;
    GLuint colorTex;
};

int main() {
    SampleFramebuffer result;

    glGenTextures(1, &result.colorTex);

    return 0;
}