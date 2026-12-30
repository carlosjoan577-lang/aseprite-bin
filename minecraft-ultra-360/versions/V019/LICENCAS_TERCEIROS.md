# Licenças de terceiros na plataforma do console
`platform/xbox360/video.c` e `gpu.c` seguem a sequência de partida, troca de tela e cópia do xsdk e da libxenon, com valores e um shader de cópia vindos deles. Este arquivo acompanha o XEX.

## xsdk (https://github.com/xenosworks/xsdk, commit 6fc9217)
```
MIT License

Copyright (c) 2026 Mena

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## libxenon (https://github.com/Free60Project/libxenon)
```
Copyright (c) 2009, free60.org
USB Stack Copyright (c) 2000,2001,2002,2003,2005, Broadcom Corporation

All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are met:
    * Redistributions of source code must retain the above copyright
      notice, this list of conditions and the following disclaimer.
    * Redistributions in binary form must reproduce the above copyright
      notice, this list of conditions and the following disclaimer in the
      documentation and/or other materials provided with the distribution.
    * Neither the name of the copyright holder nor the names of its
      contributors may be used to endorse or promote products derived
      from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY free60.org ''AS IS'' AND ANY
EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL free60.org BE LIABLE FOR ANY
DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND
ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE
```


## E-LITE Shaders 5.1.5 (LGPL-3.0)
Autor: Entokito (@Entokito). Feito sobre o MakeUp Ultra Fast de Javier Garduño (LGPL-3.0), com créditos dele a Capt Tatsu (BSL) e a Emin e gri573.
`jogo/src/luz.rs` e os programas `luz`, `agua`, `sombra` e `geral_luz` de `platform/xbox360/shaders.xsh` refazem as contas de cor, hora, céu, luz, névoa, água, vento e curva final dele, com os valores de fábrica, **modificadas** em 30/12/2026 para a GPU do Xbox 360. Nenhum arquivo ou imagem do E-LITE vai junto; o desenho das ondas foi feito aqui. O texto da licença está em `jogo/LICENSE` e `jogo/GPL-3.0.txt`, e o código-fonte destas partes, no repositório do projeto.

A curva final é uma aproximação da de Uchimura, por dmnsgn/glsl-tone-map (MIT), de onde o E-LITE a tirou.
