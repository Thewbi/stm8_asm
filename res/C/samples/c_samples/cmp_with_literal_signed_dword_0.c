// res\C\samples\c_samples\cmp_with_literal_signed_dword_0.c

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

    short pc = 32773; // 0x8005, 32773dec
    char offset = -4; // 0xFC, -4dec

    pc = pc + offset; // 0x8001, 32769dec

    // Numeric Literals are converted to signed types.
    // 32769 does not fit into a signed word but
    // is converted into a signed double-word
    if (pc == 32769) {
        return 0;
    }

    return pc;
}
