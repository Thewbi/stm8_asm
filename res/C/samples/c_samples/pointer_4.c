// res\C\samples\c_samples\pointer_4.c

int main() {

    int test_var = 1;

    int* ptr_var;

    ptr_var = &test_var;

    *ptr_var = 3;

    if (test_var == 3) {
        return 0;
    }

    return test_var;
}