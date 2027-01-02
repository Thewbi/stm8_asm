// res\C\samples\c_samples\array_12.c

int main() {

    unsigned char imageData[10];

    int j = 1;
    imageData[0] = 0;
    imageData[j + 0] = 1;
    imageData[j + 1] = 2;
    imageData[j + 2] = 3;
    imageData[j + 3] = 4;

    if (imageData[0] != 0) {
        return imageData[0];
    }

    if (imageData[1] != 1) {
        return imageData[1];
    }

    if (imageData[2] != 2) {
        return imageData[2];
    }

    if (imageData[3] != 3) {
        return imageData[3];
    }

    if (imageData[4] != 4) {
        return imageData[4];
    }

    return 0;
}