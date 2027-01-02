// res\C\samples\opengl\blit_sample_2.c

#include <windows.h>
//#include <iostream>
//#include <gl/gl.h>
//#include <GL/glew.h>

// Remove this line if linking dynamically against glew32.dll
//#define GLEW_STATIC
//#include <GL/glew.h>
//#include <GLFW/glfw3.h>
//#include <vector>

#include <glew.h>

//#include <cstdint>
//#include <cstdlib>
//#include <algorithm>

// Function Declarations

LRESULT WndProc(HWND hWnd, UINT message, WPARAM wParam, LPARAM lParam);
void EnableOpenGL(HWND hWnd, HDC* hDC, HGLRC* hRC);
void DisableOpenGL(HWND hWnd, HDC hDC, HGLRC hRC);

// Helper struct to hold our FBO and its backing texture
struct SampleFramebuffer {
	GLuint fbo;
	GLuint colorTex;
};

// 1. Creates a 256x256 FBO filled with a red/blue checkerboard pattern
SampleFramebuffer createSample256FBO() {

    // Generate 256x256 RGBA8 sample pixel data on the CPU
    //
    //

    // 256 * 256 * 4 == 0x40000;
    int width = 256;
    int height = 256;
    unsigned char pixels[0x40000];

    int y;
    for (y = 0; y < height; ++y) {
        int x;
        for (x = 0; x < width; ++x) {

            int index = (y * width + x) * 4;
            // Create 32x32 pixel checker squares
            int isEven = ((x / 32) + (y / 32)) % 2 == 0;

            pixels[index + 0] = isEven ? 255 : 0;   // Red
            pixels[index + 1] = 0;                  // Green
            pixels[index + 2] = isEven ? 0 : 255;   // Blue
            pixels[index + 3] = 255;                // Alpha
        }
    }

	SampleFramebuffer result;

	// Create and populate the 256x256 texture
	glGenTextures(1, &result.colorTex);
	glBindTexture(GL_TEXTURE_2D, result.colorTex);
	glTexImage2D(
		GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
		GL_RGBA, GL_UNSIGNED_BYTE, pixels
	);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
	glBindTexture(GL_TEXTURE_2D, 0);

	// Create the FBO and attach the texture
	__glewGenFramebuffersEXT(1, &result.fbo);
	__glewBindFramebufferEXT(GL_FRAMEBUFFER, result.fbo);
	__glewFramebufferTexture2DEXT(
		GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, result.colorTex, 0
	);

	// Verify that the framebuffer is complete
	if (__glewCheckFramebufferStatusEXT(GL_FRAMEBUFFER) != GL_FRAMEBUFFER_COMPLETE) {
		//std::cerr << "Error: Source framebuffer is incomplete!" << std::endl;
	}

	__glewBindFramebufferEXT(GL_FRAMEBUFFER, 0);

	return result;
}
/*
void updateTextureSimple(GLuint textureID, const std::vector<GLubyte>& newPixels) {
	const GLsizei width = 256;
	const GLsizei height = 256;

	glBindTexture(GL_TEXTURE_2D, textureID);

	// 1. Orphan the old texture storage to prevent GPU-CPU sync stalls
	glTexImage2D(
		GL_TEXTURE_2D, 0, GL_RGBA8, width, height, 0,
		GL_RGBA, GL_UNSIGNED_BYTE, nullptr
	);

	// 2. Upload the new 256x256 pixel data into the fresh storage
	glTexSubImage2D(
		GL_TEXTURE_2D, 0, 0, 0, width, height,
		GL_RGBA, GL_UNSIGNED_BYTE, newPixels.data()
	);

	glBindTexture(GL_TEXTURE_2D, 0);
}

void blit256Buffer(GLuint srcFBO, GLuint dstFBO = 0) {
	const GLint width = 256;
	const GLint height = 256;

	// 1. Bind the source FBO for reading and the destination FBO for drawing
	glBindFramebuffer(GL_READ_FRAMEBUFFER, srcFBO);
	glBindFramebuffer(GL_DRAW_FRAMEBUFFER, dstFBO);

	// 2. Specify which color attachment to read from and draw to
	glReadBuffer(GL_COLOR_ATTACHMENT0);
	glDrawBuffer(dstFBO == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0);

	// 3. Copy the 256x256 region from source (0,0 -> 256,256) to dest (0,0 -> 256,256)
	glBlitFramebuffer(
		0, 0, width, height,          // Source rectangle: srcX0, srcY0, srcX1, srcY1
		0, 0, width, height,          // Destination rectangle: dstX0, dstY0, dstX1, dstY1
		GL_COLOR_BUFFER_BIT,          // Buffers to copy (Color, Depth, or Stencil)
		GL_NEAREST                    // Interpolation filter (GL_NEAREST or GL_LINEAR)
		);

	// 4. Unbind framebuffers to restore default state
	glBindFramebuffer(GL_FRAMEBUFFER, 0);
}

struct PBOUploader {

	GLuint pbos[2] = { 0, 0 };
	int index = 0;
	const GLsizeiptr dataSize = 256 * 256 * 4;

	void init() {
		glGenBuffers(2, pbos);
		for (int i = 0; i < 2; ++i) {
			glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[i]);
			glBufferData(GL_PIXEL_UNPACK_BUFFER, dataSize, nullptr, GL_STREAM_DRAW);
		}
		glBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);
	}

	void updateAndBlit(GLuint textureID, GLuint srcFBO, void (*fillPixels)(GLubyte*)) {

		int nextIndex = (index + 1) % 2;

		// 1. Copy pixels from the PREVIOUS frame's PBO into the texture via DMA
		glBindTexture(GL_TEXTURE_2D, textureID);
		glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[index]);
		glTexSubImage2D(GL_TEXTURE_2D, 0, 0, 0, 256, 256, GL_RGBA, GL_UNSIGNED_BYTE, 0);

		// 2. Orphan and map the NEXT PBO so the CPU can write directly to it
		glBindBuffer(GL_PIXEL_UNPACK_BUFFER, pbos[nextIndex]);
		glBufferData(GL_PIXEL_UNPACK_BUFFER, dataSize, nullptr, GL_STREAM_DRAW);

		GLubyte* ptr = (GLubyte*)glMapBuffer(GL_PIXEL_UNPACK_BUFFER, GL_WRITE_ONLY);
		if (ptr) {
			fillPixels(ptr); // Write your 256x256 RGBA data directly into mapped memory
			glUnmapBuffer(GL_PIXEL_UNPACK_BUFFER);
		}

		glBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);
		glBindTexture(GL_TEXTURE_2D, 0);

		// 3. Blit the updated FBO to screen
		blit256Buffer(srcFBO, 0);

		// Swap PBO indices for the next frame
		index = nextIndex;
	}

	void cleanup() {
		glDeleteBuffers(2, pbos);
	}
};

// 1. Define a function that writes 256x256 RGBA pixels directly into the mapped GPU pointer
void generateAnimatedPixels(GLubyte* dstPtr) {

	static int animCounter = 0;
	static int frameCounter = 0;
	frameCounter++;
	if (frameCounter % 10 == 0) {
		animCounter++;
	}

	const int width = 256;
	const int height = 256;

	for (int y = 0; y < height; ++y) {
		for (int x = 0; x < width; ++x) {
			int index = (y * width + x) * 4;

			// Create a moving color pattern
			dstPtr[index + 0] = static_cast<GLubyte>((x + animCounter) % 256); // Red
			dstPtr[index + 1] = static_cast<GLubyte>((y + animCounter) % 256); // Green
			dstPtr[index + 2] = 128;                                            // Blue
			dstPtr[index + 3] = 255;                                            // Alpha
		}
	}
}



//template <typename T>
//constexpr const T& clamp(const T& v, const T& lo, const T& hi) {
//	return std::max(lo, std::min(v, hi));
//}

//template<typename T>
//T clamp(T val, T mn, T mx) {
//	return std::max(std::min(val, mx), mn);
//}

void generateFirePixels(GLubyte* dstPtr) {
	constexpr int width = 256;
	constexpr int height = 256;

	// Persistent state kept across frames
	static std::vector<uint8_t> heatBuffer(width * height, 0);
	static uint32_t palette[256];
	static bool initialized = false;

	// 1. One-time initialization of the color palette and bottom fire pit
	if (!initialized) {
		for (int i = 0; i < 256; ++i) {
			uint8_t r = 0, g = 0, b = 0, a = 255;

			if (i < 64) {
				r = i * 4;
			}
			else if (i < 128) {
				r = 255;
				g = (i - 64) * 4;
			}
			else if (i < 192) {
				r = 255;
				g = 255;
				b = (i - 128) * 4;
			}
			else {
				r = 255;
				g = 255;
				b = 255;
			}

			palette[i] = (a << 24) | (b << 16) | (g << 8) | r;
		}

		for (int x = 0; x < width; ++x) {
			heatBuffer[x] = 255;
		}

		initialized = true;
	}

	// 2. Flicker the bottom heat source (y = 0 in OpenGL)
	for (int x = 0; x < width; ++x) {
		heatBuffer[x] = (rand() % 10 < 8) ? 255 : 180;
	}

	// 3. Propagate heat upward with cooling and wind drift
	for (int y = 1; y < height; ++y) {
		for (int x = 0; x < width; ++x) {
			int srcIndex = (y - 1) * width + x;
			uint8_t heat = heatBuffer[srcIndex];

			if (heat == 0) {
				heatBuffer[y * width + x] = 0;
			}
			else {
				uint8_t decay = rand() % 3;
				int wind = (rand() % 3) - 1;
				int dstX = std::clamp(x + wind, 0, width - 1);
				//int dstX = clamp(x + wind, 0, width - 1);
				//int dstX = std::max(std::min(x + wind, width - 1), 0);

				uint8_t newHeat = (heat > decay) ? (heat - decay) : 0;
				heatBuffer[y * width + dstX] = newHeat;
			}
		}
	}

	// 4. Write RGBA pixels sequentially into the mapped PBO pointer
	uint32_t* rgbaOut = reinterpret_cast<uint32_t*>(dstPtr);
	for (int i = 0; i < width * height; ++i) {
		rgbaOut[i] = palette[heatBuffer[i]];
	}
}
*/
// WinMain
//int WINAPI WinMain(HINSTANCE hInstance, HINSTANCE hPrevInstance, LPSTR lpCmdLine, int iCmdShow)
int main()
{
    /*
    const GLsizei width1 = 100;
    const GLsizei height1 = 100;

    // C-array for 100x100 pixels with 4 channels (R, G, B, A)
    GLubyte pixels[width1 * height1 * 4];

    // Fill with a visible red and white checkerboard pattern
    for (int y = 0; y < height1; ++y) {
        for (int x = 0; x < width1; ++x) {
            int index = (y * width1 + x) * 4;
            bool isWhite = ((x / 10) + (y / 10)) % 2 == 0;

            pixels[index + 0] = 255;                  // Red
            pixels[index + 1] = isWhite ? 255 : 0;    // Green
            pixels[index + 2] = isWhite ? 255 : 0;    // Blue
            pixels[index + 3] = 255;                  // Alpha (fully opaque)
        }
    }

    glTexImage2D(
        GL_TEXTURE_2D, 0, GL_RGBA8, width1, height1, 0,
        GL_RGBA, GL_UNSIGNED_BYTE, pixels
    );

	WNDCLASS wc;
	HWND hWnd;
	HDC hDC;
	HGLRC hRC;
	MSG msg;
	BOOL quit = FALSE;
	float theta = 0.0f;

	// register window class
	wc.style = CS_OWNDC;
	wc.lpfnWndProc = WndProc;
	wc.cbClsExtra = 0;
	wc.cbWndExtra = 0;
	wc.hInstance = hInstance;
	wc.hIcon = LoadIcon(NULL, IDI_APPLICATION);
	wc.hCursor = LoadCursor(NULL, IDC_ARROW);
	wc.hbrBackground = (HBRUSH)GetStockObject(BLACK_BRUSH);
	wc.lpszMenuName = NULL;
	wc.lpszClassName = L"GLSample";
	RegisterClass(&wc);

	// create main window
	hWnd = CreateWindow(
		L"GLSample",
		L"OpenGL Sample",
		WS_CAPTION | WS_POPUPWINDOW | WS_VISIBLE,
		0, 0, 256, 256,
		NULL, NULL, hInstance, NULL);

	// enable OpenGL for the window
	EnableOpenGL(hWnd, &hDC, &hRC);

	// 2. Initialize GLEW (MUST happen after glfwMakeContextCurrent)
	glewExperimental = GL_TRUE;
	if (glewInit() != GLEW_OK) {
		//std::cerr << "Failed to initialize GLEW\n";
		//glfwTerminate();
		return -1;
	}

	//GLuint fboId = 0;
	//glGenFramebuffers(1, &fboId);
	//std::cout << "FBO: %d" << fboId << std::endl;

	//glBindFramebuffer(GL_READ_FRAMEBUFFER, fboId);
	//glFramebufferTexture2D(GL_READ_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, texId, 0);

	// Initialization (call once before your render loop)
	SampleFramebuffer src = createSample256FBO();

	//int counter = 1;
	//int iteration_counter = 0;

	PBOUploader uploader;
	uploader.init();

	// Instead of using the FireEffect struct, the AI was
	// asked to put the code into a function which is called
	// instead of using the FireEffect struct
	//FireEffect fire;

	// program main loop
	while (!quit)
	{
		// check for messages
		if (PeekMessage(&msg, NULL, 0, 0, PM_REMOVE))
		{
			// handle or dispatch messages
			if (msg.message == WM_QUIT)
			{
				quit = TRUE;
			}
			else
			{
				TranslateMessage(&msg);
				DispatchMessage(&msg);
			}
		}
		else
		{
			// OpenGL animation code goes here

			glClearColor(0.0f, 0.0f, 0.0f, 0.0f);
			glClear(GL_COLOR_BUFFER_BIT);

			const GLsizei width = 256;
			const GLsizei height = 256;

			// Uploads previous PBO to src.colorTex, fills next PBO via callback, and blits src.fbo

			// provide code which fills the framebuffer with test data
			//uploader.updateAndBlit(src.colorTex, src.fbo, generateAnimatedPixels);
			uploader.updateAndBlit(src.colorTex, src.fbo, generateFirePixels);

			//uploader.updateAndBlit(src.colorTex, src.fbo, [&](GLubyte* dstPtr) {
			//	fire.generatePixels(dstPtr);
			//});

			//glPushMatrix();
			//glRotatef(theta, 0.0f, 0.0f, 1.0f);
			//glBegin(GL_TRIANGLES);
			//glColor3f(1.0f, 0.0f, 0.0f); glVertex2f(0.0f, 1.0f);
			//glColor3f(0.0f, 1.0f, 0.0f); glVertex2f(0.87f, -0.5f);
			//glColor3f(0.0f, 0.0f, 1.0f); glVertex2f(-0.87f, -0.5f);
			//glEnd();
			//glPopMatrix();

			SwapBuffers(hDC);

			theta += 0.01f;
		}
	}

	uploader.cleanup();

	// shutdown OpenGL
	DisableOpenGL(hWnd, hDC, hRC);

	// destroy the window explicitly
	DestroyWindow(hWnd);

	//glfwTerminate();
    */

	//return msg.wParam;
    return 0;
}
/*
// Window Procedure
LRESULT CALLBACK WndProc(HWND hWnd, UINT message, WPARAM wParam, LPARAM lParam)
{
	switch (message)
	{
	case WM_CREATE:
		return 0;

	case WM_CLOSE:
		PostQuitMessage(0);
		return 0;

	case WM_DESTROY:
		return 0;

	case WM_KEYDOWN:
		switch (wParam)
		{

		case VK_ESCAPE:
			PostQuitMessage(0);
			return 0;

		}
		return 0;

	default:
		return DefWindowProc(hWnd, message, wParam, lParam);
	}
}

// Enable OpenGL
void EnableOpenGL(HWND hWnd, HDC* hDC, HGLRC* hRC)
{
	PIXELFORMATDESCRIPTOR pfd;
	int format;

	// get the device context (DC)
	*hDC = GetDC(hWnd);

	// set the pixel format for the DC
	ZeroMemory(&pfd, sizeof(pfd));
	pfd.nSize = sizeof(pfd);
	pfd.nVersion = 1;
	pfd.dwFlags = PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER;
	pfd.iPixelType = PFD_TYPE_RGBA;
	pfd.cColorBits = 24;
	pfd.cDepthBits = 16;
	pfd.iLayerType = PFD_MAIN_PLANE;
	format = ChoosePixelFormat(*hDC, &pfd);
	SetPixelFormat(*hDC, format, &pfd);

	// create and enable the render context (RC)
	*hRC = wglCreateContext(*hDC);
	wglMakeCurrent(*hDC, *hRC);
}

// Disable OpenGL
void DisableOpenGL(HWND hWnd, HDC hDC, HGLRC hRC)
{
	wglMakeCurrent(NULL, NULL);
	wglDeleteContext(hRC);
	ReleaseDC(hWnd, hDC);
}
*/




/*
			iteration_counter++;
			if (iteration_counter == 100) {
				iteration_counter = 0;

				counter++;
				if (counter == 32) {
					counter = 1;
				}
			}

			// Generate 256x256 RGBA8 sample pixel data on the CPU
			std::vector<GLubyte> pixels(width * height * 4);
			for (int y = 0; y < height; ++y) {
				for (int x = 0; x < width; ++x) {

					int index = (y * width + x) * 4;

					int divisor = 1 * counter;

					// Create 32x32 pixel checker squares
					bool isEven = ((x / divisor) + (y / divisor)) % 2 == 0;

					pixels[index + 0] = isEven ? 255 : 0;   // Red
					pixels[index + 1] = 0;                  // Green
					pixels[index + 2] = isEven ? 0 : 255;   // Blue
					pixels[index + 3] = 255;                // Alpha
				}
			}

			updateTextureSimple(src.colorTex, pixels);
			blit256Buffer(src.fbo, 0);
			*/

/*
struct FireEffect {
	static constexpr int width = 256;
	static constexpr int height = 256;

	// CPU-side heat buffer (0 = cold/black, 255 = white-hot)
	std::vector<uint8_t> heatBuffer;
	// 256-entry RGBA lookup table
	uint32_t palette[256];

	FireEffect() : heatBuffer(width* height, 0) {
		buildPalette();
		igniteBottomRow();
	}

	// 1. Create a color gradient: Black -> Dark Red -> Orange -> Yellow -> White
	void buildPalette() {
		for (int i = 0; i < 256; ++i) {
			uint8_t r = 0, g = 0, b = 0, a = 255;

			if (i < 64) {
				r = i * 4;
			}
			else if (i < 128) {
				r = 255;
				g = (i - 64) * 4;
			}
			else if (i < 192) {
				r = 255;
				g = 255;
				b = (i - 128) * 4;
			}
			else {
				r = 255;
				g = 255;
				b = 255;
			}

			// Pack into RGBA byte order (little-endian)
			palette[i] = (a << 24) | (b << 16) | (g << 8) | r;
		}
	}

	// 2. Set the bottom row (y = 0 in OpenGL) as the continuous heat source
	void igniteBottomRow() {
		for (int x = 0; x < width; ++x) {
			heatBuffer[x] = 255;
		}
	}

	// 3. Propagate heat upward and write RGBA colors sequentially to the PBO
	void generatePixels(GLubyte* dstPtr) {
		// Randomly flicker the bottom heat source slightly for organic flames
		for (int x = 0; x < width; ++x) {
			heatBuffer[x] = (rand() % 10 < 8) ? 255 : 180;
		}

		// Propagate heat upward from row y = 1 to height - 1
		// Note: OpenGL textures have y = 0 at the bottom, so heat moves from y-1 to y
		for (int y = 1; y < height; ++y) {
			for (int x = 0; x < width; ++x) {
				int srcIndex = (y - 1) * width + x;
				uint8_t heat = heatBuffer[srcIndex];

				if (heat == 0) {
					heatBuffer[y * width + x] = 0;
				}
				else {
					// Random cooling factor (0 to 2) controls flame height
					uint8_t decay = rand() % 3;
					// Slight horizontal wind drift (-1, 0, or +1)
					int wind = (rand() % 3) - 1;
					int dstX = std::clamp(x + wind, 0, width - 1);

					uint8_t newHeat = (heat > decay) ? (heat - decay) : 0;
					heatBuffer[y * width + dstX] = newHeat;
				}
			}
		}

		// Convert the 8-bit heat values into 32-bit RGBA pixels in the mapped PBO
		uint32_t* rgbaOut = reinterpret_cast<uint32_t*>(dstPtr);
		for (int i = 0; i < width * height; ++i) {
			rgbaOut[i] = palette[heatBuffer[i]];
		}
	}
};*/