// res\C\samples\c_sample_2\print_unsigned_char_numeric_hexadecimal_6.c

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

int print_unsigned_char_numeric_hexadecimal(unsigned char data)
{
    unsigned char buffer[3];
    buffer[0] = 0;
    buffer[1] = 0;
    buffer[2] = 0;

    if ((buffer[0] == 0) && (buffer[1] == 0) && (buffer[2] == 0)) {
        //print_string("Buffer initialized!"); putchar(13); putchar(10);
    } else {
        //print_string("Buffer NOT initialized!"); putchar(13); putchar(10);
        return 0;
    }

    //unsigned char data = 1; // 0x01
    //unsigned char data = 11; // 0x0B
    //unsigned char data = 15; // 0x0F
    //unsigned char data = 16; // 0x10
    //unsigned char data = 17; // 0x11
    //unsigned char data = 64; // 0x40
    //unsigned char data = 127; // 0x7F
    //unsigned char data = 128; // 0x80
    //unsigned char data = 168; // 0xA8
    //unsigned char data = 255; // 0xFF

    unsigned char remainder = 0;
    unsigned char quotient = 0;

    int text_len = 0;
    //while (data > 0) {
    while (data != 0) {

        //print_string("Next iteration!"); putchar(13); putchar(10);

        int x = 559;

        remainder = data % 16;

        //if (remainder == 0x0F) {
        //    print_string("Remainder OK!"); putchar(13); putchar(10);
        //}

        buffer[text_len] = remainder;

        int y = 123;

        data = data / 16;
        //data = data >> 4;

        //if (data == 0x0F) {
        //    print_string("Quotient 0x0F!"); putchar(13); putchar(10);
        //}
        //if (data == 0x00) {
        //    print_string("Quotient 0x00!"); putchar(13); putchar(10);
        //}

        text_len = text_len + 1;

        if (data == 0) {
            //print_string("Div Iteration Break!"); putchar(13); putchar(10);
            break;
        }
    }

    //print_string("Div iteration done!"); putchar(13); putchar(10);

    //if (text_len == 0) {
    //    print_string("text_len == 0"); putchar(13); putchar(10);
    //} else if (text_len == 1) {
    //    print_string("text_len == 1"); putchar(13); putchar(10);
    //} else if (text_len == 2) {
    //    print_string("text_len == 2"); putchar(13); putchar(10);
    //} else if (text_len == 3) {
    //    print_string("text_len == 3"); putchar(13); putchar(10);
    //}

    //print_string("Printing starts ..."); putchar(13); putchar(10);

    int vv = 0;

    // in reverse order, walk through the buffer
    int i = 0;
    for (i = text_len; i > 0; i--) {

        //print_string("Printing iteration ..."); putchar(13); putchar(10);
//
        //if (i == 0) {
        //    print_string("i == 0"); putchar(13); putchar(10);
        //} else if (i == 1) {
        //    print_string("i == 1"); putchar(13); putchar(10);
        //} else if (i == 2) {
        //    print_string("i == 2"); putchar(13); putchar(10);
        //} else if (i == 3) {
        //    print_string("i == 3"); putchar(13); putchar(10);
        //}

        // retrieve the number to output
        int z = 765;
        int j = i + (-1);
        unsigned char char_data = buffer[j];
        vv = 0;

        // convert decimal number to hex digit
        if ((char_data >= 0) && (char_data <= 9)) {

            //print_string("option A"); putchar(13); putchar(10);

            vv = char_data + 48;

        } else if ((char_data >= 10) && (char_data <= 15)) {

            // 65 is the ASCII code for 'A'
            // As we want to map the number 10 to 'A'
            // first subtract 10 to arrive at an offset from zero,
            // then add 65 to arrive at an offset from 'A'

            //vv = char_data - 10 + 65; // this does not work!

            //print_string("option B"); putchar(13); putchar(10);

            vv = char_data + 55; // this works!

        } else {

            //print_string("option C"); putchar(13); putchar(10);

        }

        //print_string("putchar vv ..."); putchar(13); putchar(10);

        putchar(vv);
    }

    print_string("STOP"); putchar(13); putchar(10);

    return 0;
}

int main() {

/*
    int i = 0;
    for (i = 0; i < 10; i++) {
        unsigned char data = 0xFF;
        print_unsigned_char_numeric_hexadecimal(data);
    }
*/

    int i = 0;
    for (i = 0; i < 3; i++) {

        unsigned char op_code = 0x20;
        switch (op_code) {
            case 0x00:
                print_unsigned_char_numeric_hexadecimal(op_code); putchar(13); putchar(10);
                break;
            case 0x10:
                print_unsigned_char_numeric_hexadecimal(op_code); putchar(13); putchar(10);
                break;
            case 0x20:
                print_unsigned_char_numeric_hexadecimal(op_code); putchar(13); putchar(10);
                break;
            default:
                break;
        }
    }

    return 0;
}