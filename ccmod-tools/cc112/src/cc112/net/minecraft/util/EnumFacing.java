package cc112.net.minecraft.util;

/** 1.12.2 EnumFacing (order DOWN, UP, NORTH, SOUTH, WEST, EAST; horizontal index S=0 W=1 N=2 E=3). */
public enum EnumFacing {
    DOWN(0, 1, -1, 0, -1, 0), UP(1, 0, -1, 0, 1, 0), NORTH(2, 3, 2, 0, 0, -1),
    SOUTH(3, 2, 0, 0, 0, 1), WEST(4, 5, 1, -1, 0, 0), EAST(5, 4, 3, 1, 0, 0);

    private final int index, opposite, horizontalIndex, dx, dy, dz;
    private static final EnumFacing[] HORIZONTALS = new EnumFacing[4];
    static { for (EnumFacing f : values()) if (f.horizontalIndex >= 0) HORIZONTALS[f.horizontalIndex] = f; }

    EnumFacing(int index, int opposite, int horizontalIndex, int dx, int dy, int dz) {
        this.index = index; this.opposite = opposite; this.horizontalIndex = horizontalIndex; this.dx = dx; this.dy = dy; this.dz = dz;
    }
    public int func_176745_a() { return index; }                       // getIndex
    public int func_176736_b() { return horizontalIndex; }             // getHorizontalIndex
    public EnumFacing func_176734_d() { return values()[opposite]; }   // getOpposite
    public int func_82601_c() { return dx; }                           // getFrontOffsetX
    public int func_96559_d() { return dy; }                           // getFrontOffsetY
    public int func_82599_e() { return dz; }                           // getFrontOffsetZ
    public static EnumFacing func_176731_b(int i) { return HORIZONTALS[Math.abs(i % HORIZONTALS.length)]; } // getHorizontal
    public String func_176610_l() { return name().toLowerCase(); }      // getName

    public enum Plane implements Iterable<EnumFacing> {
        HORIZONTAL, VERTICAL;
        public EnumFacing[] func_179516_a() { return this == HORIZONTAL ? new EnumFacing[]{NORTH, EAST, SOUTH, WEST} : new EnumFacing[]{UP, DOWN}; }
        public java.util.Iterator<EnumFacing> iterator() { return java.util.Arrays.asList(func_179516_a()).iterator(); }
    }
}
