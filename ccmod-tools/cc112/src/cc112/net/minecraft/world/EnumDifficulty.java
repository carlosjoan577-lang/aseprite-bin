package cc112.net.minecraft.world;
public enum EnumDifficulty {
    PEACEFUL(0), EASY(1), NORMAL(2), HARD(3);
    private final int id;
    EnumDifficulty(int id) { this.id = id; }
    public int func_151525_a() { return id; }
}
