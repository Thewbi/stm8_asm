// res\C\samples\opengl\struct_17.c

// The problem is that currently the type system
// case-sensitive. Every type is converted to
// lowercase. This means that after type-deffing MSG,
// the variable msg is misinterpreted for the type
// MSG and taking the address of a type is illegal!
//
// Solution make variables and types case-sensitive.
// That way MSG is a type and msg is a variable
// and the code will be correct!

struct tagTEST {
    int a;
};

typedef struct tagTEST TEST;

int func_1(TEST* param_1) {
    return 0;
}

int main() {

    TEST test;
    func_1(&test);

    return 0;
}
