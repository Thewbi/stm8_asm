// res\C\samples\c_samples\struct_return_0.c

// this struct fits into RAX entirely.
// In Windows ABI it is returned by value via RAX

struct SampleFramebuffer {
    int fbo;
    int colorTex;
};

struct SampleFramebuffer test_function() {

    struct SampleFramebuffer frame_buffer;
    frame_buffer.fbo = 1;
    frame_buffer.colorTex = 2;

    return frame_buffer;
}

int main() {

    struct SampleFramebuffer result = test_function();

    return result.fbo;
}