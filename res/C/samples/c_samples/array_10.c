// res\C\samples\c_samples\array_10.c

int main() {
    unsigned char buffer[3];
    buffer[0] = 0xFA;
    buffer[1] = 0;
    buffer[2] = 0;

    char temp = buffer[0];

    if (temp == 0xFA) {
        return 0;
    }

    return temp;
}