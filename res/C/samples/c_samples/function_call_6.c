// res\C\samples\c_samples\function_call_6.c

int putchar(int c);

int print_string(char* s)
{
    int len = 0;
    int val = 0;
    do {
        val = *s;           // retrieve current char
        s = s + 1;          // increment pointer for next loop
        if (val != 0) {     // increment string length
            int result = putchar(val);
            len++;
        }
    } while (val != 0);

    return 0;
}

void function_1(char *lpBuffer) {
    print_string("function call success!");
    return;
}

int main() {

    function_1(0);
    //function_1("test");

    return 0;
}