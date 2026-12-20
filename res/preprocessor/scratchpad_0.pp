// res\C\samples\c_samples\float_2.c

//__asm {
//    mov eax, 1
//}

//int main() {
//    return 0;
//}

//int main() {
//
//    float a = 3.14159f;
//
//    return 1;
//}

// res\C\samples\c_samples\array_7.c

// res\C\samples\c_samples\function_call_10.c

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
