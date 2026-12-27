// res\C\samples\c_samples\pointer_to_struct_member_1.c

struct SampleFramebuffer {
    int fbo;
    int colorTex;
};

void test_function(int count, int* colorTexture) {
    *colorTexture = 5;
}

int main() {
    struct SampleFramebuffer result;
    result.fbo = 1;
    result.colorTex = 2;

    test_function(1, &result.colorTex);

    if (result.colorTex == 5) {
        return 0;
    }

    return result.colorTex;
}