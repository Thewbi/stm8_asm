// res\C\samples\c_sample_2\print_string_len_0.c

int putchar(int c);

// MSVC will not compile without const, GCC will, clang I do not know
//#define CONST_INSERT const
#define CONST_INSERT

int print_string_len(CONST_INSERT char* s, int max_output_len)
{
    int len = 0;
    int val = 0;

    do {
        val = *s; // retrieve current char
        s = s + 1; // increment pointer for next loop
        if (val != 0) {
            int result = putchar(val);
            len++; // increment string length
        }
    } while ((val != 0) && (len < max_output_len));

    return len;
}

int main() {

    CONST_INSERT char* string_value = "Hello World";
    print_string_len(string_value, 5);

    return 0;
}