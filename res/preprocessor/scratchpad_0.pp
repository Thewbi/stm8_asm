// res\C\samples\c_samples\function_call_9.c

int test_func(int* arr) {
    //return *arr;
    return arr[0];
    //return 0;
}

int main() {

    int arr[3];
    arr[0] = 11;
    arr[1] = 22;
    arr[2] = 33;

    return test_func(&arr);
}