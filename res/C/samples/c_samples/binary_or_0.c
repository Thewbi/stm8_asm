// res\C\samples\c_samples\binary_or_0.c

int main() {

    int z_flag = 1; // zero flag, initially true
    int n_flag = 0; // subtract flag, initially false. 1 if a subtraction is performed
    int h_flag = 1; // half-carry, initially true
    int c_flag = 1; // carry, initially true

    // Accumulator A, 8-bit register
    unsigned char A = 0x01; // initially uninitialized, but here it is set to zero
    // Flags F, 8-bit register
    //unsigned char F = 0xB0;
    unsigned char F = ((z_flag << 3) | (n_flag << 2) | (h_flag << 1) | (c_flag << 0)) << 4;

    return F;
}