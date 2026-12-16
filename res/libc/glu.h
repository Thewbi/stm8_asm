#ifndef GLU_H_
#define GLU_H_

#include <gl.h>

// https://learn.microsoft.com/de-de/windows/win32/opengl/gluperspective
//void WINAPI gluPerspective(
//   GLdouble fovy,
//   GLdouble aspect,
//   GLdouble zNear,
//   GLdouble zFar
//);
void gluPerspective(
   GLdouble fovy,
   GLdouble aspect,
   GLdouble zNear,
   GLdouble zFar
);

#endif