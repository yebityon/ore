#include <metal_stdlib>
using namespace metal;

// vertex shader -> (x,y,z,w)
vertex float4 vertex_main(uint vid [[vertex_id]]) {
    float2 positions[3] = {
        float2( 0.0,  0.5),
        float2(-0.5, -0.5),
        float2( 0.5, -0.5)
    };
    return float4(positions[vid], 0.0, 1.0);
}

// fragment shader(r,g,b,a)
fragment float4 fragment_main(float4 position [[position]]) {
    return float4(1.0, 1.0, 1.0, 1.0);
}
