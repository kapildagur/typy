/* A program that writes through the runtime as a compiled TyPy program does. A str is
   two words passed in two registers; "hello\n" is inline, and its last byte holds the
   inline flag 0x80, the ASCII flag 0x40 and the length 6. */
#include <stdint.h>

void typy_start(void);
int typy_finish(void);
void typy_write_stdout(uint64_t first, uint64_t second);

int main(void) {
    typy_start();
    typy_write_stdout(0x00000a6f6c6c6568ULL, 0xc600000000000000ULL);
    return typy_finish();
}
