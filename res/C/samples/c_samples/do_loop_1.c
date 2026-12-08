// res\C\samples\c_samples\do_loop_1.c

int putchar(int c);

int print_unsigned_char_numeric_hexadecimal(unsigned char data)
{
    if (data == 0) {
        //putchar('0');
        //putchar('x');
        putchar('0');
        putchar('0');
        return 0;
    }
    unsigned char buffer[3];
    buffer[0] = 0;
    buffer[1] = 0;
    buffer[2] = 0;

    int text_len = 0;
    while (data > 0) {
        buffer[text_len] = data % 16;
        text_len = text_len + 1;
        data = data / 16;
        if (data == 0) {
            break;
        }
    }
    //putchar('0');
    //putchar('x');
    text_len = text_len - 1;
    int i = 0;
    for (i = text_len; i >= 0; i--) {
         int temp = buffer[i];

         //int vv = temp + 48;
         //putchar(vv);

         //if (temp < 10) {
         //   putchar('a');
         //} else {
         //   putchar('b');
         //}

         switch (temp) {
            case 0: putchar('0'); break;
            case 1: putchar('1'); break;
            case 2: putchar('2'); break;
            case 3: putchar('3'); break;
            case 4: putchar('4'); break;
            case 5: putchar('5'); break;
            case 6: putchar('6'); break;
            case 7: putchar('7'); break;
            case 8: putchar('8'); break;
            case 9: putchar('9'); break;
            case 10: putchar('A'); break;
            case 11: putchar('B'); break;
            case 12: putchar('C'); break;
            case 13: putchar('D'); break;
            case 14: putchar('E'); break;
            case 15: putchar('F'); break;
            default: break;
         }

/*
         if (temp == 0) {
            putchar('0');
         } else if (temp == 1) {
            putchar('1');
         } else if (temp == 2) {
            putchar('2');
         } else if (temp == 3) {
            putchar('3');
         } else if (temp == 4) {
            putchar('4');
         } else if (temp == 5) {
            putchar('5');
         } else if (temp == 6) {
            putchar('6');
         } else if (temp == 7) {
            putchar('7');
         } else if (temp == 8) {
            putchar('8');
         } else if (temp == 9) {
            putchar('9');
         } else if (temp == 10) {
            putchar('A');
         } else if (temp == 11) {
            putchar('B');
         } else if (temp == 12) {
            putchar('C');
         } else if (temp == 13) {
            putchar('D');
         } else if (temp == 14) {
            putchar('E');
         } else if (temp == 15) {
            putchar('F');
         }
*/
    }

    return 0;
}

int main() {
    int count = 100;

    do {
        count = count - 1;

        unsigned char hex = count;
        print_unsigned_char_numeric_hexadecimal(hex); putchar(13); putchar(10);
    } while (count > 0);

    return count;
}
