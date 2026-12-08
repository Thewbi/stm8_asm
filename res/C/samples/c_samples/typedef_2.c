// res\C\samples\c_samples\typedef_2.c

/**/
struct point {
    int x;
};
typedef struct point point_t;

/*
typedef struct point {
    int x;
} point_t;
*/

int main() {
    point_t pt;
    pt.x = 17;

    if (pt.x == 17) {
        return 0;
    }

    return pt.x;
}
