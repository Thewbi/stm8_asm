// res\C\samples\c_samples\variable_declaration_1.c

int test_func(int a, int b, int c) {
    return 2;
}

int main() {

    int res = test_func(1, 2, 3);
    if (res == 2) {
        return 0;
    }

    return res;
}