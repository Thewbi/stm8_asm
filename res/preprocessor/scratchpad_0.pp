// res\C\samples\c_samples\binary_and_0.c

int main() {

    short PC = 0x1234;

    unsigned char pc_hi;
    unsigned char pc_lo;
    pc_hi = (PC >> 8) & 0xFF;
    pc_lo = (PC >> 0) & 0xFF;

    if (pc_hi == 0x12) {
        return 0;
    }

    return pc_hi;
}

/*
int main() {

    short PC = 0x1234;

    unsigned char pc_hi;
    unsigned char pc_lo;

    pc_hi = (PC >> 8);
    pc_hi = pc_hi & 0xFF;

    pc_lo = (PC >> 0);
    pc_lo = pc_lo & 0xFF;

    //return pc_hi;
    return pc_lo;
}
*/