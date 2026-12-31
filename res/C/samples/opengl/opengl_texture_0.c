// res\C\samples\opengl\opengl_texture_0.c

void display() {

    glClear(GL_COLOR_BUFFER_BIT);

    glEnable(GL_TEXTURE_2D);
    glBindTexture(GL_TEXTURE_2D, textureID);

    // Reset color to white so the texture renders with its true colors
    glColor3f(1.0f, 1.0f, 1.0f);

    glBegin(GL_QUADS);
        // Bottom-Left
        glTexCoord2f(0.0f, 0.0f);
        glVertex2f(-0.5f, -0.5f);

        // Bottom-Right
        glTexCoord2f(1.0f, 0.0f);
        glVertex2f( 0.5f, -0.5f);

        // Top-Right
        glTexCoord2f(1.0f, 1.0f);
        glVertex2f( 0.5f,  0.5f);

        // Top-Left
        glTexCoord2f(0.0f, 1.0f);
        glVertex2f(-0.5f,  0.5f);
    glEnd();

    glDisable(GL_TEXTURE_2D);
    glFlush();
}