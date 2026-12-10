// res\C\samples\c_samples\function_pointer_0.c

int WndProc(int a) {
    return 0;
}

struct test_struct {
    void* fpt;
};

int main() {
    struct test_struct test_st;
    test_st.fpt = WndProc;
    return 0;
}