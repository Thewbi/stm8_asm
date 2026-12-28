// res\C\samples\c_samples\function_call_12.c

struct SampleFramebuffer {
    int fbo;
    int colorTex;
};

int test_function(int data) {
    return data;
}

int main() {
    struct SampleFramebuffer framebuffer;

    framebuffer.fbo = 5;

    int result = test_function(framebuffer.fbo);

    if (result == 5) {
        return 0;
    }

    return result;
}