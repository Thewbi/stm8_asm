// res\C\samples\c_sample_2\gameboy_decoder_2.c

// Links
// https://gbdev.io/pandocs/The_Cartridge_Header.html
// https://archive.gbdev.io/salvage/decoding_gbz80_opcodes/Decoding%20Gamboy%20Z80%20Opcodes.html

// https://gbdev.io/rgbds-live/
// https://www.inspiredpython.com/course/game-boy-emulator/game-boy-emulator-writing-the-z80-disassembler

// The source code of the ROM is here:
// https://github.com/nitro2k01/bgbtest/blob/master/src/bgbtest.asm

// 00 C3 50 01
//
// 00 - 00 is nop
//
// C3 [50 01] - C3 is jump, the next two byte are a big-endian 2 byte address: 0x0150
//
// F3 31 FE FF F0 44 FE 90 20 FA AF E0 40 21 00 80
//
// Disassembly
//
// Offset	    Bytes	        Assembly	        Effect
// +00	        F3	            DI	                Disables interrupts.
// +01	        31 FE FF        LD SP, $FFFE	    Sets the stack pointer to $FFFE (top of HRAM).
// -- WAITVBL --------------------------------------------------------------------------------------
// +04	        F0 44	        LDH A, ($44)	    Reads LY ($FF44), the current LCD scanline.
// +06	        FE 90	        CP $90	            Compares A with $90 (144, the start of VBlank).
// +08	        20 FA           JR NZ, -$06	        Loops back to +04 (LDH A, ($44)) until LY == $90.
// -------------------------------------------------------------------------------------------------
// +0A	        AF	            XOR A	            Sets A to $00.
// +0B	        E0 40	        LDH ($40), A	    Writes $00 to LCDC ($FF40), turning off the LCD.
// +0D	        21 00 80        LD HL, $8000	    Loads $8000 (start of VRAM tile data) into HL.
//

//#include <stdio.h>

//#define BYTE_BUFFER_SIZE 10240
//#define BYTE_BUFFER_SIZE 0x7FFF
//#define BYTE_BUFFER_SIZE 32767
//#define BYTE_BUFFER_SIZE 65535
#define BYTE_BUFFER_SIZE 65536

int putchar(int c);
int malloc(int amount_of_bytes);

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

int print_unsigned_char_numeric_decimal(unsigned char data)
{
    unsigned char buffer[3];
    buffer[0] = 0;
    buffer[1] = 0;
    buffer[2] = 0;

    int text_len = 0;
    while (data > 0) {
        buffer[text_len] = data % 10;
        text_len = text_len + 1;
        data = data / 10;
        if (data == 0) {
            break;
        }
    }
    text_len = text_len - 1;
    int i = 0;
    for (i = text_len; i >= 0; i--) {
         int temp = buffer[i];
         int vv = temp + 48;
         putchar(vv);
    }

    return 0;
}

int print_unsigned_char_numeric_hexadecimal(unsigned char data)
{
    unsigned char buffer[3];
    buffer[0] = 0;
    buffer[1] = 0;
    buffer[2] = 0;

    //if ((buffer[0] == 0) && (buffer[1] == 0) && (buffer[2] == 0)) {
    //    print_string("Buffer initialized!"); putchar(13); putchar(10);
    //} else {
    //    print_string("Buffer NOT initialized!"); putchar(13); putchar(10);
    //    return 0;
    //}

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

        //int x = 559;

        remainder = data % 16;

        //if (remainder == 0x0F) {
        //    print_string("Remainder OK!"); putchar(13); putchar(10);
        //}

        buffer[text_len] = remainder;

        //int y = 123;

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
        //int z = 765;
        int j = i - 1;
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

    return 0;
}

int print_cpu_state(unsigned char A, unsigned char F, int PC)
{
    /*
    print_string("AF: ");
    print_unsigned_char_numeric_hexadecimal(A);
    print_unsigned_char_numeric_hexadecimal(F);
    putchar(13);
    putchar(10);
    */

    /*
    print_string("PC: ");
    unsigned char pc_hi = 0x00;
    unsigned char pc_lo = 0x00;
    //pc_hi = (PC >> 8) & 0xFF;
    //pc_lo = (PC >> 0) & 0xFF;
    print_unsigned_char_numeric_hexadecimal(pc_hi);
    print_unsigned_char_numeric_hexadecimal(pc_lo);
    putchar(13);
    putchar(10);
    */

    /*
    print_string("--------------------------------");
    putchar(13);
    putchar(10);
    */

    return 0;
}

int CreateFileA(char* lpFileName,
    int dwDesiredAccess,
    int dwShareMode,
    int lpSecurityAttributes,
    int dwCreationDisposition,
    int dwFlagsAndAttributes,
    int hTemplateFile);

int WriteFile(
    int hFile,
    char* lpBuffer,
    int nNumberOfBytesToWrite,
    long lpNumberOfBytesWritten,
    long lpOverlapped);

int ReadFile(
    int hFile,
    char* lpBuffer,
    int nNumberOfBytesToRead,
    long lpNumberOfBytesRead,
    long lpOverlapped);


int main() {

    int file_handle = 0;

    file_handle = CreateFileA(
        "C:\\users\\lapto\\Downloads\\bgbw64\\bgbtest.gb",
        0x80000000,     // dwDesiredAccess (GENERIC_READ: 0x80000000)
        1,              // dwShareMode (FILE_SHARE_READ: 0x00000001)
        0,              // lpSecurityAttributes
        3,              // dwCreationDisposition (OPEN_EXISTING: 3)
        0x80,           // dwFlagsAndAttributes (FILE_ATTRIBUTE_READONLY: 1, FILE_ATTRIBUTE_NORMAL: 0x80)
        3               // hTemplateFile
    );

    unsigned char buffer[BYTE_BUFFER_SIZE];

    ReadFile(
        file_handle,    // hFile - file handle
        buffer,         // lpBuffer - the buffer to store read data into
        BYTE_BUFFER_SIZE,  // nNumberOfBytesToRead
        0,              // lpNumberOfBytesRead
        0               // lpOverlapped
    );

    unsigned char op_code = 0;
    int temp_addr = 0;
    int temp_compute = 0;
    int i = 0;

    int a_idx = 0;
    int b_idx = 0;

    // 16-bit	Hi	Lo	Name/Function
    // AF	    A	-	Accumulator & Flags
    // BC	    B	C	BC
    // DE	    D	E	DE
    // HL	    H	L	HL
    // SP	    -	-	Stack Pointer
    // PC	    -	-	Program Counter/Pointer

    int z_flag = 1; // zero flag, initially true
    int n_flag = 0; // subtract flag, initially false. 1 if a subtraction is performed
    int h_flag = 1; // half-carry, initially true
    int c_flag = 1; // carry, initially true

    // Accumulator A, 8-bit register
    unsigned char A = 0x01; // initially uninitialized, but here it is set to zero
    // Flags F, 8-bit register
    unsigned char F = 0xB0;
    //unsigned char F = ((z_flag << 3) | (n_flag << 2) | (h_flag << 1) | (c_flag << 0)) << 4;
    //
    char B = 0x00;
    char C = 0x13;
    //
    char D = 0x00;
    char E = 0xD8;
    //
    int HL = 0x014D;
    // Stack Pointer register, 16-bit register
    int SP = 0xFFFE; // initially uninitialized, but here it is set to zero
    // Program Counter
    int PC = 0x0100;

    for (i = 0; i < 30; i++) {

        // DEBUG
        //print_cpu_state(A, F, PC);

        // DEBUG
        if (i == 15) {
            print_string("VBLANK!!!"); putchar(13); putchar(10);
            buffer[0xFF44] = 144;
        }

        op_code = buffer[PC];

        // DEBUG
        print_unsigned_char_numeric_decimal(op_code); putchar(13); putchar(10);
        //print_unsigned_char_numeric_hexadecimal(op_code); putchar(13); putchar(10);

        // https://meganesu.github.io/generate-gb-opcodes/
        switch (op_code) {

            case 0x00:
                print_string("[NOP] 0x00"); putchar(13); putchar(10);

                PC = PC + 1;
                break;

            case 0x11:
                print_string("[LD rr, nn] 0x11"); putchar(13); putchar(10);

                // page 41, 3 Bytes, 3 machine cycles

                // LD rr, nn: Load 16-bit register / register pair
                // Load to the 16-bit register rr, the immediate 16-bit data nn.
                // rr is DE in this specific case (See table on page 169)

                // this instruction loads a 16 bit immediate into the register BC

                a_idx = PC + 1;
                b_idx = PC + 2;

                //temp_compute = 0;
                //temp_compute = (buffer[b_idx] << 8) + buffer[a_idx];
                //BC = temp_compute;

                D = buffer[b_idx];
                E = buffer[a_idx];

                PC = PC + 3;
                break;

            case 0x20:
                print_string("[JR] 0x20, Jump Relative"); putchar(13); putchar(10);

                // page 123, 2 Bytes, 3 machine cycles (cc=true), 2 machine cycles (cc=false)

                // JR NZ, s8
                // JR cc, e: Relative jump (conditional)

                a_idx = PC + 1;
                int xyz = 557;
                char jump_offset = buffer[a_idx];

                PC = PC + 2;
                if (z_flag == 0) {
                    // DEBUG
                    print_string("[JR] Jump Relative - Taking jump ..."); putchar(13); putchar(10);

                    PC = PC + jump_offset;
                }

                //if (z_flag == 0) {
                //    PC = PC + jump_offset;
                //} else {
                //    PC = PC + 2;
                //}
                break;

            case 0x21:
                print_string("[LD] 0x21"); putchar(13); putchar(10);

                // page 41, 3 Bytes, 3 Cycle
                // Encoding: opcode + LSB(nn) + MSB(nn)
                // LD rr, nn: Load 16-bit register / register pair rr with immediate nn
                // rr is HL for the specific instruction 0x21
                //
                // Dieser Befehl laedt einen direkten 16-Bit-Wert (Immediate)
                // in das 16-Bit-Registerpaar HL

                a_idx = PC + 1;
                b_idx = PC + 2;
                temp_compute = 0;
                temp_compute = (buffer[b_idx] << 8) + buffer[a_idx];

                HL = temp_compute;

                PC = PC + 3;
                break;

            case 0x31: // 49dec
                print_string("[LD] 0x31"); putchar(13); putchar(10);

                //print_string("[LD] 7.3 16-bit load instructions\n");

                // 7.3 16-bit load instructions
                // LD rr, nn // general form
                // LD SP, nn // this specific form (register rr is hardset to SP. SP is the stack pointer register)
                // the two bytes following the opcode are nn. nn is a 16 bit value. nn is stored MSB
                // Load to the 16-bit register rr, the immediate 16-bit data nn.
                // Here, the register

                a_idx = PC + 1;
                b_idx = PC + 2;
                temp_addr = 0;
                temp_addr = (buffer[b_idx] << 8) + buffer[a_idx];

                SP = temp_addr;

                // TODO: load temp into stack pointer register SP

                PC = PC + 3;
                break;

            case 0x7B: // 123dec

                print_string("[LD r, r*] 0x7B, TODO"); putchar(13); putchar(10);

                // LD r, r': Load register (register)
                // copy the 8 bit source register r' into the destination register r

                // page 22, 1 byte, 1 cycle

                break;

            case 0xAF:
                print_string("[XOR] 0xAF"); putchar(13); putchar(10);

                // page 72, 1 Byte, 1 Cycle
                //print_string("Wurst");
                //print_unsigned_char_numeric_hexadecimal(0xAF);

                // opcode 0xAF is XOR A (also written XOR A, A),
                // which performs a bitwise exclusive-OR of register A
                // with itself and stores 0x00 back into A.

                // XOR A            Sets A to $00.
                A = 0;

                PC = PC + 1;
                break;

            case 0xC3: // 195dec
                print_string("[JP] 0xC3"); putchar(13); putchar(10);

                temp_addr = 0;

                //temp = (buffer[PC+2] << 8) + buffer[PC+1];
                //PC = temp;

                //if (temp == 0x0150) {
                //    print_string("Korrekt");
                //} else {
                //    print_string("Inkorrekt");
                //}

                a_idx = PC + 1;
                b_idx = PC + 2;
                temp_addr = 0;
                temp_addr = (buffer[b_idx] << 8) + buffer[a_idx];

                //if (temp == 0x0150) {
                //    print_string("Korrekt");
                //} else {
                //    print_string("Inkorrekt");
                //}

                PC = temp_addr;
                break;

            case 0xC5:
                print_string("[PUSH BC] 0xC5, TODO!"); putchar(13); putchar(10);
                break;

            case 0xCD:
                print_string("[CD] 0xCD, call function"); putchar(13); putchar(10);

                // page 125, 3 bytes, 6 cycles

                // CALL nn: Call function

                // the address of the function to jump to is the unsigned 16 bit
                // immediate which follows the opcode

                a_idx = PC + 1;
                b_idx = PC + 2;
                temp_addr = 0;
                temp_addr = (buffer[b_idx] << 8) + buffer[a_idx];

                // the current PC is pushed onto the stack first

                SP = SP - 1;
                //write_memory(addr=SP, data=msb(PC));
                buffer[SP] = (PC >> 8) & 0xFF;

                SP = SP - 1;
                //write_memory(addr=SP, data=lsb(PC))
                buffer[SP] = (PC >> 0) & 0xFF;

                PC = temp_addr;
                break;

            case 0xD5:
                print_string("[PUSH DE] 0xD5 - TODO!"); putchar(13); putchar(10);
                break;

            case 0xE0:
                print_string("[LD] 0xE0"); putchar(13); putchar(10);

                // page 36, 2 bytes, 3 cycles

                // The name load h of the operation is misleading!
                // the operation writes to memory!
                // It also first loads part of the address from memory
                // so it really first loads, then stores

                // 1. load the byte after the opcode. The value is called n
                // 2. construct a 16 bit address from 0xFF and n (0xFF00+n)
                // 3. take the accumulator 8-bit value
                // 4. write the 8-bit accumulator to the address

                // load and construct address
                a_idx = PC + 1;
                temp_addr = 0;
                temp_addr = (0xFF << 8) + buffer[a_idx];

                // store
                buffer[temp_addr] = A;

                PC = PC + 2;
                break;

            case 0xE5:
                print_string("[PUSH HL] 0xE5 - TODO"); putchar(13); putchar(10);
                break;

            case 0xF0:
                print_string("[LDH] 0xF0, LDH A, (n): Load accumulator (direct 0xFF00+n)"); putchar(13); putchar(10);

                // 2 bytes, 3 cycles

                //
                // reads one byte (n) from memory
                // extends the byte to 0xFF00+n
                // treats the extended immediate 16-bit value as an address
                // loads a byte from said address and transfers the byte into the 8-bit register A (Accumulator)
                //

                a_idx = PC + 1;
                temp_addr = 0;
                temp_addr = (0xFF << 8) + buffer[a_idx];

                //printf("temp_addr %d\n", temp_addr);

                // load byte from memory at address temp
                A = buffer[temp_addr];

                //if (A == 0x00) {
                //    print_string("Korrekt A");
                //} else {
                //    print_string("Inkorrekt A");
                //    //print_unsigned_char_numeric_decimal(A);
                //}

                PC = PC + 2;
                break;

            case 0xF3: // 243dec
                print_string("[DI] 0xF3, Disable Interrupts, [HALT] Halt system clock"); putchar(13); putchar(10);

                // page 132, 1 byte, 1 cycle

                // TODO: what does this mean "Halt system clock"
                // what is the emulator supposed to do here?

                PC = PC + 1;
                break;

            case 0xF5:
                print_string("[PUSH AF] 0xF5"); putchar(13); putchar(10);

                // page 44, 1 byte, 4 cycles

                // SP = SP - 1
                // write_memory(addr=SP, data=msb(AF));
                // SP = SP - 1
                // write_memory(addr=SP, data=lsb(AF));

                SP = SP - 1;
                buffer[SP] = A;

                SP = SP - 1;
                buffer[SP] = F;

                PC = PC + 1;
                break;

            case 0xFE: // 254dec
                print_string("[CP] 0xFE, Compare (immediate)"); putchar(13); putchar(10);

                // 2 cycles, 2 bytes

                // CP n: Compare (immediate)

                // Subtracts from the 8-bit A register, the immediate data n,
                // and updates flags based on the result.
                //
                // This instruction is basically identical to SUB n,
                // but does not update the A register.

                a_idx = PC + 1;
                temp_addr = 0;
                temp_compute = buffer[a_idx];

                temp_compute = A - temp_compute;

                // Update the F register (flags)
                // lower nibble is always 0
                // upper nibble contains the four flags
                //
                //int z_flag = 1; // zero flag, initially true
                //int n_flag = 0; // subtract flag, initially false
                //int h_flag = 1; // half-carry, initially true
                //int c_flag = 1; // carry, initially true
                z_flag = temp_compute == 0;
                n_flag = 1; // cp performs a subtraction
                h_flag = 0;
                c_flag = 1;

                F = ((z_flag << 3) | (n_flag << 2) | (h_flag << 1) | (c_flag << 0)) << 4;

                PC = PC + 2;
                break;

            default:
                print_string("Unknown"); putchar(13); putchar(10);
                print_unsigned_char_numeric_decimal(op_code); putchar(13); putchar(10);
                //print_unsigned_char_numeric_hexadecimal(op_code); putchar(13); putchar(10);
                break;
        }
    }

    print_string("end"); putchar(13); putchar(10);

    return 0;
}