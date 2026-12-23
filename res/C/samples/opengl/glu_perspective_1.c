// res\C\samples\opengl\glu_perspective_1.c

#include <glu.h>

// Calculate The Aspect Ratio Of The Window
//gluPerspective(45.0f, (GLfloat)width / (GLfloat)height, 0.1f, 100.0f);

int main() {

    //float width = 640.0f;
    //float height = 480.0f;

    //float field_of_view_y = 45.0f;
    //float width_as_float = (GLfloat) width;
    //float height_as_float = (GLfloat) height;
    //float aspect_ratio = width_as_float / height_as_float;
    //float zNear = 0.1f;
    //float zFar = 100.0f;

    //gluPerspective(field_of_view_y, aspect_ratio, zNear, zFar);




    double field_of_view_y = 45.0;
    //float width_as_float = (GLfloat) width;
    double width_as_float = 640.0;
    //float height_as_float = (GLfloat) height;
    double height_as_float = 480.0;
    double aspect_ratio = width_as_float / height_as_float;
    double zNear = 0.1;
    double zFar = 100.0;

    gluPerspective(field_of_view_y, aspect_ratio, zNear, zFar);

    return 0;
}