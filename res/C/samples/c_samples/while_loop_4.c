// res\C\samples\c_samples\while_loop_4.c

int putchar(int c);

int main() {

    unsigned char data = 10;

    while (data >= 1) {
        putchar('d');

        data = data - 1;
    }

    return 0;
}
