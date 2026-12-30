"""stubs.py hello.h > stubs.c : cada import do módulo vira uma função que avisa e para."""
import re, sys
print('#include "hello.h"\n#include <stdio.h>\n#include <stdlib.h>\nstatic void para(const char*n){fprintf(stderr,"import chamado: %s\\n",n);exit(9);}')
for m in re.finditer(r"^(\w+) (w2c_horizon_\w+)\((.*)\);$", open(sys.argv[1]).read(), re.M):
    print("%s %s(%s){para(\"%s\");%s}" % (m[1], m[2], m[3], m[2], "" if m[1] == "void" else "return 0;"))
