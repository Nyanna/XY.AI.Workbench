pub(crate) const HARNESSEmbedding: &str = r#"
#include <cstdio>
#include <cstdlib>
#include <vector>
int main(int argc, char** argv) {
    if (argc < 6) return 2;
    unsigned long long n = strtoull(argv[3], 0, 10);
    unsigned int normalize = (unsigned int)atoi(argv[4]);
    unsigned int dt = (unsigned int)atoi(argv[5]);
    int count = 0;
    if (cudaGetDeviceCount(&count) != cudaSuccess || count == 0) return 77;
    size_t in_elems = (size_t)n * DIM;
    size_t width = dt == 0 ? 4 : 2;
    size_t out_bytes = in_elems * width;
    size_t total = out_bytes + 32;
    std::vector<float> h(in_elems);
    FILE* f = fopen(argv[1], "rb");
    if (!f) return 3;
    if (fread(h.data(), 4, in_elems, f) != in_elems) return 4;
    fclose(f);
    float* d_src = 0;
    unsigned char* d_dst = 0;
    if (cudaMalloc(&d_src, in_elems * 4) != cudaSuccess) return 5;
    if (cudaMalloc(&d_dst, total) != cudaSuccess) return 5;
    cudaMemcpy(d_src, h.data(), in_elems * 4, cudaMemcpyHostToDevice);
    cudaMemset(d_dst, 0xCD, total);
    EmbeddingWriteParams params = {d_src, d_dst + 3, n, normalize, dt};
    embedding_write<<<(unsigned int)n, 32>>>(params);
    if (cudaGetLastError() != cudaSuccess) return 6;
    if (cudaDeviceSynchronize() != cudaSuccess) return 7;
    std::vector<unsigned char> o(total);
    cudaMemcpy(o.data(), d_dst, total, cudaMemcpyDeviceToHost);
    FILE* g = fopen(argv[2], "wb");
    if (!g) return 8;
    fwrite(o.data(), 1, total, g);
    fclose(g);
    return 0;
}
"#;
