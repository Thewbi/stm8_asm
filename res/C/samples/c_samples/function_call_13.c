// res\C\samples\c_samples\function_call_13.c

int test_func_1(int a, int b, int c, int d, int e, int f) {
    return a;
}

int test_func_2(int a, int b, int c, int d, int e, int f) {
    return b;
}

int test_func_3(int a, int b, int c, int d, int e, int f) {
    return c;
}

int test_func_4(int a, int b, int c, int d, int e, int f) {
    return d;
}

int test_func_5(int a, int b, int c, int d, int e, int f) {
    return e;
}

int test_func_6(int a, int b, int c, int d, int e, int f) {
    return f;
}

int main() {
    //return test_func_1(1, 2, 3, 4, 5, 6);
    //return test_func_2(1, 2, 3, 4, 5, 6);
    //return test_func_3(1, 2, 3, 4, 5, 6);
    //return test_func_4(1, 2, 3, 4, 5, 6);
    //return test_func_5(1, 2, 3, 4, 5, 6);
    int result = test_func_6(1, 2, 3, 4, 5, 6);
    if (result != 0) {
        return 0;
    }
    return result;
}