// res\C\samples\c_samples\function_declaration_void_parameter_0.c

int test_function(void) {
    return 12;
}

int main() {
    if (test_function() == 12) {
        return 0;
    }
    return 1;
}