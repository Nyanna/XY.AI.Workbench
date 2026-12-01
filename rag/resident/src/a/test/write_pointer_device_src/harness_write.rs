pub(crate) const HARNESSWrite: &str = r#"
#include <cstdio>
#include <cstdlib>
#include <vector>
#include <algorithm>
#include <utility>
typedef unsigned long long ull;

__global__ void k_claim(WriteState* s, const ull* lens, ull* out, int n, int mode) {
  int i = blockIdx.x * blockDim.x + threadIdx.x;
  if (i >= n) return;
  const ull len = lens[i];
  ull r;
  if (mode == 0) {
    r = wp_claim(s, len);
  } else if (mode == 1) {
    r = wp_claim_warp(s, len);
  } else if ((threadIdx.x % 3u) != 0u) {
    r = wp_claim_warp(s, len);
  } else {
    r = wp_claim(s, len);
  }
  out[i] = r;
}

static int fail(const char* what, int mode, int scenario) {
  printf("FAIL %s (mode %d, scenario %d)\n", what, mode, scenario);
  return 1;
}

static int run(int mode, int scenario, int n) {
  const bool zeros = scenario < 2;
  ull* lens;
  ull* out;
  WriteState* s;
  cudaMallocManaged(&s, sizeof(WriteState));
  cudaMallocManaged(&lens, n * sizeof(ull));
  cudaMallocManaged(&out, n * sizeof(ull));
  ull sum = 0;
  for (int i = 0; i < n; i++) {
    ull v = (ull)(((unsigned)i * 2654435761u) >> 7) % 9ull;
    if (!zeros && v == 0) v = 1;
    lens[i] = v;
    sum += v;
  }
  ull cap = sum + 1000;
  if (scenario == 1) cap = sum;
  if (scenario == 2) cap = sum / 2;
  if (scenario == 3) cap = 7;
  s->ptr = 0;
  s->overflow_min = 0xffffffffffffffffull;
  s->capacity = cap;
  s->overflow_flag = 0;
  s->logged = 0;
  k_claim<<<(n + 127) / 128, 128>>>(s, lens, out, n, mode);
  cudaError_t e = cudaDeviceSynchronize();
  if (e != cudaSuccess) {
    printf("FAIL cuda: %s\n", cudaGetErrorString(e));
    return 1;
  }
  int rc = 0;
  const bool expect_overflow = sum > cap;
  if (s->ptr != sum) rc = fail("ptr", mode, scenario);
  if ((s->overflow_flag != 0) != expect_overflow) rc = fail("flag", mode, scenario);
  if ((s->logged != 0) != expect_overflow) rc = fail("logged", mode, scenario);
  ull valid = std::min(std::min(s->overflow_min, s->ptr), s->capacity);
  std::vector<std::pair<ull, ull> > won;
  int failed = 0;
  for (int i = 0; i < n; i++) {
    if (out[i] == 0xffffffffffffffffull) {
      failed++;
    } else {
      if (out[i] + lens[i] > cap) rc = fail("range", mode, scenario);
      if (lens[i] > 0) won.push_back(std::make_pair(out[i], lens[i]));
    }
  }
  if ((failed > 0) != expect_overflow) rc = fail("failed count", mode, scenario);
  std::sort(won.begin(), won.end());
  ull pos = 0;
  for (size_t k = 0; k < won.size(); k++) {
    if (won[k].first != pos) { rc = fail("tiling", mode, scenario); break; }
    pos += won[k].second;
  }
  if (pos != valid) rc = fail("valid length", mode, scenario);
  cudaFree(s);
  cudaFree(lens);
  cudaFree(out);
  return rc;
}

int main() {
  int devices = 0;
  if (cudaGetDeviceCount(&devices) != cudaSuccess || devices == 0) {
    printf("SKIP\n");
    return 0;
  }
  int rc = 0;
  for (int mode = 0; mode < 3; mode++) {
    for (int scenario = 0; scenario < 4; scenario++) {
      rc |= run(mode, scenario, 4096 + 37);
    }
  }
  if (rc == 0) printf("OK\n");
  return rc;
}
"#;
