package org.lwjgl.opengl;
import baker.GL;
public class GL11 {
    public static void glPushMatrix() { GL.push(); } public static void glPopMatrix() { GL.pop(); }
    public static void glTranslatef(float x, float y, float z) { GL.translate(x, y, z); } public static void glTranslated(double x, double y, double z) { GL.translate(x, y, z); }
    public static void glScalef(float x, float y, float z) { GL.scale(x, y, z); } public static void glScaled(double x, double y, double z) { GL.scale(x, y, z); }
    public static void glRotatef(float a, float x, float y, float z) { GL.rotate(a, x, y, z); } public static void glRotated(double a, double x, double y, double z) { GL.rotate(a, x, y, z); }
    public static int glGenLists(int n) { return GL.genList(); }
    public static void glNewList(int l, int m) { GL.newList(l); } public static void glEndList() { GL.endList(); } public static void glCallList(int l) { GL.call(l); }
    public static void glColor4f(float r, float g, float b, float a) { GL.color(r, g, b, a); } public static void glColor3f(float r, float g, float b) { GL.color(r, g, b, 1); }
    public static void glEnable(int c) { if (c == 3042) GL.blend(true); if (c == 2896) GL.lighting(true); if (c == 2884) GL.cull(true); }
    public static void glDisable(int c) { if (c == 3042) GL.blend(false); if (c == 2896) GL.lighting(false); if (c == 2884) GL.cull(false); }
    public static void glBlendFunc(int s, int d) { GL.blendFunc(s, d); }
}
