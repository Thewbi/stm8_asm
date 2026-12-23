// res\C\samples\c_samples\float_9.c

int test_func(float a) {
    return 12;
}

int main() {

    float z = -5.0f;
    int result = test_func(z);

    if (result == 12) {
        return 0;
    }

    return 1;
}