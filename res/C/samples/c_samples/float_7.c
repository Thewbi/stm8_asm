// res\C\samples\c_samples\float_7.c

#include <stdbool.h>

bool are_floats_equal(float a, float b) {
    return fabsf(a - b) <= 0.000001f;
}

int main() {
    //float x = 0.1f + 0.2f;
    float x = 0.3f;
    float y = 0.3f;

    if (are_floats_equal(x, y)) {
        //printf("Equal!\n");
        return 0;
    } else {
        //printf("Not equal!\n");
        return 1;
    }
    return 0;
}