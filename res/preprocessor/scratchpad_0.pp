// res\C\samples\c_samples\add_negative_signed_short_to_unsigned_int_0.c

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

    // the value 2147516420dec does not fit into unsigned int.
    // the value 2147516420dec does fit into signed int.
    //
    // in Rust, parsing the string "2147516420" into i32 will fail.

    unsigned int pc = 0x80008004; // 0x80008004, 2147516420dec
    short offset = -4; // 0xFC, -4dec

    pc = pc + offset; // 0x80008000, 2147516416dec

    if (pc == 0x80008000) {
        return 0;
    }

    return pc;
}