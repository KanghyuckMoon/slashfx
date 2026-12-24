// Plays a slashfx flipbook. Works in the built-in pipeline and in URP.
Shader "slashfx/Flipbook"
{
    Properties
    {
        [NoScaleOffset] _MainTex ("Flipbook", 2D) = "black" {}
        _Grid ("Columns, rows", Vector) = (8, 8, 0, 0)
        _Frame ("Frame", Float) = 0
        _Brightness ("Brightness", Float) = 1
        // metres by which the picture is moved towards the camera for the depth test only, so the floor does not cut it
        _Pull ("Depth pull", Float) = 5
    }
    SubShader
    {
        Tags { "Queue" = "Transparent" "RenderType" = "Transparent" "IgnoreProjector" = "True" }
        Blend One OneMinusSrcAlpha
        ZWrite Off
        Cull Off
        Pass
        {
            CGPROGRAM
            #pragma vertex vert
            #pragma fragment frag
            #include "UnityCG.cginc"

            sampler2D _MainTex;
            float4 _Grid;
            float _Frame, _Brightness, _Pull;

            struct v2f { float4 pos : SV_POSITION; float2 uv : TEXCOORD0; };

            v2f vert(appdata_base v)
            {
                v2f o;
                float3 at = UnityObjectToViewPos(v.vertex.xyz);
                o.pos = mul(UNITY_MATRIX_P, float4(at, 1));
                float4 near = mul(UNITY_MATRIX_P, float4(at * max(1 - _Pull / length(at), 0.1), 1));
                o.pos.z = near.z / near.w * o.pos.w;
                float column = fmod(_Frame, _Grid.x);
                float row = floor(_Frame / _Grid.x);
                // rows count from the top of the sheet, texture coordinates from the bottom
                o.uv = float2((column + v.texcoord.x) / _Grid.x, 1.0 - (row + 1.0 - v.texcoord.y) / _Grid.y);
                return o;
            }

            half4 frag(v2f i) : SV_Target
            {
                half4 c = tex2Dlod(_MainTex, float4(i.uv, 0, 0));
                return half4(c.rgb * _Brightness, c.a);
            }
            ENDCG
        }
    }
}
