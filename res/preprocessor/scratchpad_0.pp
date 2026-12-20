// res\C\samples\c_samples\for_loop_3.c

int main() {

    int result = 0;
    int i = 0;
    for (i = 3; i >= 0; i--) {
         result = result + i;
    }

    if (result == 6) {
        return 0;
    }

    return result;
}
