// res\C\samples\c_samples\subscript_2.c

void setValueZero(int* arr) {
    arr[0] = 0;
}

int main() {

    int arr[] = { 10, 20, 30 };

    setValueZero(arr);

    if (arr[0] == 0) {
        return 0;
    }

    return arr[0];
}