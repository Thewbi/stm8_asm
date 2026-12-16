// res\C\samples\c_samples\variable_declaration_4.c

#include <gl.h>

GLuint test_func(GLuint a, GLuint b, GLuint* c) {
    //return a + b + c;
    return a + b;
}

int main() {

    GLuint a = 1;
    GLuint b = 2;
    GLuint c = 3;

    GLuint res = test_func(a, b, &c);
    if (res == 3) {
        return 0;
    }

    return res;
}