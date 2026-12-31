// res\C\samples\c_samples\array_11.c

int main() {

    unsigned char imageData[10];

    unsigned char* buffer_ptr = imageData;

    unsigned char color = 255;

    buffer_ptr[0] = color;

    return buffer_ptr[0];
}