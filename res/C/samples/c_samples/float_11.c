// res\C\samples\c_samples\float_11.c

int test_func(float a) {
    return 12;
}

int main() {

    int result = test_func(1.0f);

    if (result == 12) {
        return 0;
    }

    return 1;
}