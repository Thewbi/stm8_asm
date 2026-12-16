// res\C\samples\c_samples\variable_declaration_0.c

int test_func() {
    return 2;
}

int main() {

    int res = test_func();
    if (res == 2) {
        return 0;
    }

    return res;
}