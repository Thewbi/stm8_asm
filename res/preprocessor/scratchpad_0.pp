// res\C\samples\opengl\glew_init.c

#define GLEW_STATIC // Remove this line if linking dynamically against glew32.dll

#include <glew.h>

int main() {

    // The call to glewInit() will fail as long as there is a current
    // rendering context! This means this sample will only prove
    // that the call is executed, but the return value will be 0x01
    // which is an error code.

    // GLenum GLEWAPIENTRY glewInit (void);
    GLenum glew_init_result = glewInit();

    if (glew_init_result == GLEW_ERROR_NO_GL_VERSION) {
        return 0;
    }

    return glew_init_result;
}
