// res\C\samples\c_samples\function_pointer_1.c

int test_function() {
    return 0;
}

int main() {
    void* ptr;

    ptr = test_function;

    return 0;
}