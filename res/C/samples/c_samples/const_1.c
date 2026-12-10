// res\C\samples\c_samples\const_1.c

// MSVC will not compile without const, GCC will, clang I do not know
//#define CONST_INSERT const
#define CONST_INSERT

int main() {

    CONST_INSERT char* string_value = "test";

    return 0;
}