// res\C\samples\c_samples\deref_0.c

int deref(char *s)
{
    int val = *s;

    return val;
}

int main() {
    int result = deref("Hello World!");

    // 72dec == 0x48 == 'H' in ASCII table
    if (result == 72) {
        return 0;
    }

    return result;
}

