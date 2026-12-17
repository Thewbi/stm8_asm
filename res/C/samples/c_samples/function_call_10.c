// res\C\samples\c_samples\function_call_10.c

int putchar(int c);
int print_string(char* s);
int print_unsigned_char_numeric_decimal(unsigned char data);


//void standardMatrixMult(int* matrixA, int* matrixB, int* matrixC, int rows, int columns) {
void standardMatrixMult(int matrixA, int matrixB, int matrixC, int rows, int columns) {
    unsigned char temp_uchar = columns;
    print_unsigned_char_numeric_decimal(temp_uchar); putchar(13); putchar(10);
}

int main() {

    int a = 1;
    int b = 2;
    int c = 3;
    int rows = 4;
    int columns = 5;

    //standardMatrixMult(&a, &b, &c, rows, columns);
    standardMatrixMult(a, b, c, rows, columns);

    //unsigned char temp_uchar = 123;
    //print_unsigned_char_numeric_decimal(temp_uchar); putchar(13); putchar(10);

    return 0;
}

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

int print_unsigned_char_numeric_decimal(unsigned char data)
{
    if (data == 0) {
        int vv = 48;
        putchar(vv);
        return 0;
    }

    unsigned char buffer[3];
    //buffer[0] = 0;
    //buffer[1] = 0;
    //buffer[2] = 0;

    int text_len = 0;
    while (data > 0) {
        buffer[text_len] = data % 10;
        text_len = text_len + 1;
        data = data / 10;
        if (data == 0) {
            break;
        }
    }
    text_len = text_len - 1;
    int i = 0;
    for (i = text_len; i >= 0; i--) {
         int temp = buffer[i];
         int vv = temp + 48;
         putchar(vv);
    }

    return 0;
}