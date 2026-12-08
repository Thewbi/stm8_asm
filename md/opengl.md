# Approach

## Approach: MSVC

The first approach was to call functions from assembly and link against raylib using the MSVC linker which caused many unresolved dependencies which I could not resolve because it seems that UCRT fights against libucrt.lib. I have no idea how to get the code to compile manually. Also looking at a working C/C++ build of the raylib new-window sample did not work

## Approach: GCC in Mingw64

Open a Mingw64 window and install raylib:

```
pacman -S mingw-w64-x86_64-raylib
```

clone

```
git clone https://github.com/Ich-Bin-Alex/raylib-asm
```

build compile.bat and the example will run.
The downside is that it does not us MSVC bug GCC.

## Approach: NASM on windows

clone: https://github.com/szobek69420/opengl_assembly

build and run the sample on windows.
Exit using the escape button (the app will capture your mouse)

The downside is that it uses NASM as the assembler and alink.exe as the linker.

## Approach: Using plain OpenGL and Framebuffer Extension

To learn how to create a window using MSVC MASM, watch this video:

```
https://www.youtube.com/watch?v=SIDL4-SBFLc
```

Also load the code from here and look at chapter 15:

```
https://github.com/CodingQuest2023/AssemblyX64_Tutorial
```

The OpenGL part is centered around calls to glBlitFramebuffer().
Framebuffers are not a core OpenGL feature but they are provided
by an extension.

Using OpenGL extensions can be complicated which
is why so called loaders exist. Loaders are third-party libraries
which make using extensions transparent. One popular loader
is glew (https://glew.sourceforge.net/).

First, download a precompiled
version of glew: https://github.com/nigels-com/glew/releases/download/glew-2.3.1/glew-2.3.1-win32.zip
Unzip it and update the MSVC projects include and lib paths to use the folder.
Then as an additional link dependency use glew32s.lib from the lib folder.

Also set the projects subsystem to windows or just create a windowed application in the first place.
subsystem windows: project properties > Linker > system > subsystem: windows

Once glew can be linked against, add the initialization code for glew:

```
// 2. Initialize GLEW (MUST happen after glfwMakeContextCurrent)
glewExperimental = GL_TRUE;
if (glewInit() != GLEW_OK) {
	//std::cerr << "Failed to initialize GLEW\n";
	//glfwTerminate();
	return -1;
}
```

The idea is to be able to fill a rectangle with pixels and draws those pixels
using OpenGL instead of using the OpenGL functions that draw lines or triangles.

It is important to fill a rectangle with pixels because the PPU of the Gameboy
emulator outputs a pixel rectangle.

Here is the code which draws the rectangle using pixel buffers:
res\opengl_test.zip
