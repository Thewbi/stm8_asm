// res\C\samples\c_samples\bool_3.c

#include <stdbool.h>

int main() {

    bool done = false;

    int result = !done;
    if (result == 1) {
        return 0;
    }

    return !done;
}
