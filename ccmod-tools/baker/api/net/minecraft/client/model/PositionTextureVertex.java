package net.minecraft.client.model;
import net.minecraft.util.math.Vec3d;
public class PositionTextureVertex {
    public Vec3d field_78243_a; public float field_78241_b, field_78242_c;
    public PositionTextureVertex(float x, float y, float z, float u, float v) { this(new Vec3d(x, y, z), u, v); }
    public PositionTextureVertex(Vec3d p, float u, float v) { field_78243_a = p; field_78241_b = u; field_78242_c = v; }
    public PositionTextureVertex func_78240_a(float u, float v) { return new PositionTextureVertex(field_78243_a, u, v); }
}
