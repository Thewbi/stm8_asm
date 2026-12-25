#ifndef GLEW_H_
#define GLEW_H_

#include <gl.h>

// Make the project a windowed project:
// subsystem windows: project properties > Linker > system > subsystem: windows

// GLEW the extension wrangler is a library that helps working with OpenGL extensions
// such as framebuffers. Windows does not come with glew, you need to download the release
// (https://github.com/nigels-com/glew/releases/download/glew-2.3.1/glew-2.3.1-win32.zip)
// unzip, then add the include and lib folders to the MSVC linker. You need to use
// glew32s.lib as an additional dependency.

/* error codes */
#define GLEW_OK 0
#define GLEW_NO_ERROR 0
#define GLEW_ERROR_NO_GL_VERSION 1  /* missing GL version */
#define GLEW_ERROR_GL_VERSION_10_ONLY 2  /* Need at least OpenGL 1.1 */
#define GLEW_ERROR_GLX_VERSION_11_ONLY 3  /* Need at least GLX 1.2 */
#define GLEW_ERROR_NO_GLX_DISPLAY 4  /* Need GLX display for GLX support */

//GLenum GLEWAPIENTRY glewInit (void);
GLenum glewInit();

void glGenTextures (GLsizei n, GLuint *textures);

#endif // GLEW_H_