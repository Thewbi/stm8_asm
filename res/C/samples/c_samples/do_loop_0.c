// res\C\samples\c_samples\do_loop_0.c

int main() {
    int count = 5;
    do {
        count = count - 1;
        count = count + 1;
        count = count - 1;
    } while (count > 0);

    return count;
}
