import org.objectweb.asm.*;
import org.objectweb.asm.commons.*;
import java.io.*;
import java.nio.file.*;
import java.util.*;
import java.util.jar.*;
import java.util.zip.*;

/**
 * cc112 tool.
 *   remap <in.jar> <out.jar>        : moves net/minecraft/** and net/minecraftforge/** to cc112/** (mod classes untouched)
 *   link  <mod.jar> <shim.jar>...   : lists members/classes referenced by the (already remapped) mod that no shim defines
 */
public class Cc112Tool {
    static final String P = "cc112/";
    static final String[] MOVE = {"net/minecraft/", "net/minecraftforge/"};

    static String move(String n) {
        for (String m : MOVE) if (n.startsWith(m)) return P + n;
        return n;
    }

    static class Rm extends Remapper {
        @Override public String map(String internalName) { return move(internalName); }
    }

    public static void main(String[] a) throws Exception {
        if (a[0].equals("remap")) remap(a[1], a[2]);
        else if (a[0].equals("link")) link(a);
        else throw new IllegalArgumentException(a[0]);
    }

    static void remap(String in, String out) throws Exception {
        int n = 0;
        try (ZipFile z = new ZipFile(in); ZipOutputStream o = new ZipOutputStream(new FileOutputStream(out))) {
            for (Enumeration<? extends ZipEntry> e = z.entries(); e.hasMoreElements(); ) {
                ZipEntry ze = e.nextElement();
                if (ze.isDirectory()) continue;
                byte[] b = z.getInputStream(ze).readAllBytes();
                String name = ze.getName();
                if (name.endsWith(".class")) {
                    ClassReader cr = new ClassReader(b);
                    ClassWriter cw = new ClassWriter(0);
                    cr.accept(new ClassRemapper(cw, new Rm()), 0);
                    b = cw.toByteArray();
                    name = move(name.substring(0, name.length() - 6)) + ".class";
                    n++;
                }
                o.putNextEntry(new ZipEntry(name));
                o.write(b);
                o.closeEntry();
            }
        }
        System.err.println("remapped classes: " + n);
    }

    static class CI {
        String name, sup; String[] ifs; Set<String> methods = new HashSet<>(), fields = new HashSet<>(); boolean iface;
    }

    static Map<String, CI> load(String jar) throws Exception {
        Map<String, CI> m = new HashMap<>();
        try (ZipFile z = new ZipFile(jar)) {
            for (Enumeration<? extends ZipEntry> e = z.entries(); e.hasMoreElements(); ) {
                ZipEntry ze = e.nextElement();
                if (!ze.getName().endsWith(".class")) continue;
                ClassReader cr = new ClassReader(z.getInputStream(ze).readAllBytes());
                CI c = new CI();
                c.name = cr.getClassName(); c.sup = cr.getSuperName(); c.ifs = cr.getInterfaces();
                c.iface = (cr.getAccess() & Opcodes.ACC_INTERFACE) != 0;
                cr.accept(new ClassVisitor(Opcodes.ASM9) {
                    public MethodVisitor visitMethod(int acc, String n, String d, String s, String[] ex) { c.methods.add(n + d); return null; }
                    public FieldVisitor visitField(int acc, String n, String d, String s, Object v) { c.fields.add(n + ":" + d); return null; }
                }, ClassReader.SKIP_CODE);
                m.put(c.name, c);
            }
        }
        return m;
    }

    static boolean has(Map<String, CI> u, String cls, String key, boolean method, Set<String> seen) {
        if (!seen.add(cls)) return false;
        CI c = u.get(cls);
        if (c == null) return false;
        if (method ? c.methods.contains(key) : c.fields.contains(key)) return true;
        if (c.sup != null && has(u, c.sup, key, method, seen)) return true;
        for (String i : c.ifs) if (has(u, i, key, method, seen)) return true;
        return false;
    }

    static void link(String[] a) throws Exception {
        Map<String, CI> universe = new HashMap<>();
        Map<String, CI> mod = load(a[1]);
        universe.putAll(mod);
        for (int i = 2; i < a.length; i++) universe.putAll(load(a[i]));
        TreeSet<String> missingClasses = new TreeSet<>();
        TreeSet<String> missingMembers = new TreeSet<>();
        TreeMap<String, Integer> useCount = new TreeMap<>();
        try (ZipFile z = new ZipFile(a[1])) {
            for (Enumeration<? extends ZipEntry> e = z.entries(); e.hasMoreElements(); ) {
                ZipEntry ze = e.nextElement();
                if (!ze.getName().endsWith(".class")) continue;
                ClassReader cr = new ClassReader(z.getInputStream(ze).readAllBytes());
                String self = cr.getClassName();
                cr.accept(new ClassVisitor(Opcodes.ASM9) {
                    void cls(String n) {
                        if (n == null || n.startsWith("[")) return;
                        if (n.startsWith(P) && !universe.containsKey(n)) missingClasses.add(n);
                    }
                    public void visit(int v, int acc, String name, String sig, String sup, String[] ifs) {
                        cls(sup); if (ifs != null) for (String i : ifs) cls(i);
                    }
                    public MethodVisitor visitMethod(int acc, String n, String d, String s, String[] ex) {
                        return new MethodVisitor(Opcodes.ASM9) {
                            public void visitTypeInsn(int op, String t) { cls(t); }
                            public void visitMethodInsn(int op, String o, String n2, String d2, boolean itf) {
                                if (o.startsWith("[")) return;
                                cls(o);
                                if (o.startsWith(P) && universe.containsKey(o)) {
                                    if (!has(universe, o, n2 + d2, true, new HashSet<>()))
                                        missingMembers.add(o + "." + n2 + d2);
                                } else if (o.startsWith(P)) {
                                    missingMembers.add(o + "." + n2 + d2);
                                }
                            }
                            public void visitFieldInsn(int op, String o, String n2, String d2) {
                                cls(o);
                                if (o.startsWith(P) && universe.containsKey(o)) {
                                    if (!has(universe, o, n2 + ":" + d2, false, new HashSet<>()))
                                        missingMembers.add(o + "." + n2 + ":" + d2);
                                } else if (o.startsWith(P)) {
                                    missingMembers.add(o + "." + n2 + ":" + d2);
                                }
                            }
                        };
                    }
                }, ClassReader.SKIP_FRAMES);
            }
        }
        System.out.println("# classes missing: " + missingClasses.size());
        for (String s : missingClasses) System.out.println("C " + s);
        System.out.println("# members missing: " + missingMembers.size());
        for (String s : missingMembers) System.out.println("M " + s);
    }
}
