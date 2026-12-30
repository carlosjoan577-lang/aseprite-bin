/* Executa um mod.wasm do Horizon já convertido por wasm2c: confere horizon_layout e a tabela CALLS.
   Os imports do jogo estão em stubs.c (gerado) e param o programa se forem chamados. */
#include <stdio.h>
#include <stdlib.h>
#include "hello.h"
#if defined(__BYTE_ORDER__) && __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
#define AT(m, a) (m)->data[(m)->size - 1 - (a)] /* wasm2c espelha a memória em big-endian */
#else
#define AT(m, a) (m)->data[a]
#endif
struct w2c_horizon { int x; };
int main(void) {
    static w2c_hello h; static struct w2c_horizon host;
    wasm_rt_init();
    wasm2c_hello_instantiate(&h, &host);
    printf("layout %016llx\n", (unsigned long long)w2c_hello_horizon_layout(&h));
    w2c_hello_horizon_in(&h, 0);
    unsigned long long r = w2c_hello_horizon_hook(&h, 0xFFFFFF04u);
    unsigned p = (unsigned)(r >> 32), n = (unsigned)r, f = 2166136261u;
    wasm_rt_memory_t *m = w2c_hello_memory(&h);
    if (n == 0xFFFFFFFFu) { puts("recusado"); return 1; }
    for (unsigned i = 0; i < n; i++) f = (f ^ AT(m, p + i)) * 16777619u;
    printf("calls %u bytes fnv %08x memoria %u KiB\n", n, f, (unsigned)(m->size >> 10));
    return 0;
}
