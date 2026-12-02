// res\C\samples\c_samples\sign_extension_0.c

int main() {

    unsigned char uchar_data = 253; // -3

    // the compiler needs to sign extend the
    // unsigned char to an int because
    // the destination type is a signed type!
    int temp_int = uchar_data;

    return temp_int;
}