RWTexture2DArray<unorm float4> image_storage_2d_array : register(u0);
Texture2DArray<float4> image_2d_array : register(t1);

uint NagaRWNumLayers2DArray(RWTexture2DArray<unorm float4> tex)
{
    uint4 ret;
    tex.GetDimensions(ret.x, ret.y, ret.z);
    return ret.z;
}

uint NagaNumLayers2DArray(Texture2DArray<float4> tex)
{
    uint4 ret;
    tex.GetDimensions(0, ret.x, ret.y, ret.z, ret.w);
    return ret.z;
}

[numthreads(1, 1, 1)]
void main()
{
    uint layers = (NagaRWNumLayers2DArray(image_storage_2d_array) + NagaNumLayers2DArray(image_2d_array));
    image_storage_2d_array[int3((int(0)).xx, (layers - 1u))] = (1.0).xxxx;
    return;
}
