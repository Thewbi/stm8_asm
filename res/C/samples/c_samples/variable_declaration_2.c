// res\C\samples\c_samples\variable_declaration_2.c

#include <gl.h>

GLuint test_func(GLuint a, GLuint b, GLuint c) {
    return 2;
}

int main() {

    GLuint res = test_func(1, 2, 3);
    if (res == 2) {
        return 0;
    }

    return res;
}