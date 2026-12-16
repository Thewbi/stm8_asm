#ifndef GL_H_
#define GL_H_

typedef unsigned int GLenum;
typedef unsigned char GLboolean;
typedef unsigned int GLbitfield;
typedef signed char GLbyte;
typedef short GLshort;
typedef int GLint;
typedef int GLsizei;
typedef unsigned char GLubyte;
typedef unsigned short GLushort;
typedef unsigned int GLuint;
typedef float GLfloat;
typedef float GLclampf;
typedef double GLdouble;
typedef double GLclampd;
typedef void GLvoid;

/* MatrixMode */
#define GL_MODELVIEW                      0x1700
#define GL_PROJECTION                     0x1701
#define GL_TEXTURE                        0x1702

// https://learn.microsoft.com/en-us/windows/win32/opengl/glviewport
//
//void WINAPI glViewport(
//   GLint   x,
//   GLint   y,
//   GLsizei width,
//   GLsizei height
//);
void glViewport(
   GLint   x,
   GLint   y,
   GLsizei width,
   GLsizei height
);

// https://learn.microsoft.com/de-de/windows/win32/opengl/glmatrixmode
//
//void WINAPI glMatrixMode(
//   GLenum mode
//);
void glMatrixMode(
   GLenum mode
);

// https://learn.microsoft.com/de-de/windows/win32/opengl/glloadidentity
//
//void WINAPI glLoadIdentity(void);
void glLoadIdentity();

#endif