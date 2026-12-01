// res\C\samples\c_samples\binary_array_comparison_1.c

int main() {

    unsigned char buffer[3];
    buffer[0] = 0;
    buffer[1] = 0;
    buffer[2] = 0;

    // DEBUG
    int x = 123;

    if ((buffer[0] == 0) && (buffer[1] == 0) && (buffer[2] == 0)) {
        return 0;
    }

    return 1;
}