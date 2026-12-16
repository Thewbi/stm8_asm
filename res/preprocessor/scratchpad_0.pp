// res\C\samples\c_samples\add_negative_signed_short_to_int_0.c

// 1. convert the smaller type to the larger type using sign extension!
// - the type checking visitor needs to insert a CAST node above the smaller
//   operand which sign extends casts to the larger data type
// - TODO: test the same for
//   short+byte
//   word+short, word+byte
//   dword+word, dword+short, dword+byte
//   qword+dword, qword+word, qword+short, qword+byte
//
// 2. perform the binary operation in the larger type

int main() {

    int pc = 0x1000; // 0x1000, 4096dec
    short offset = -4; // 0xFC, -4dec

    pc = pc + offset; // 0x0ffc, 4092dec

    if (pc == 4092) {
        return 0;
    }

    return pc;
}