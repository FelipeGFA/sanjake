# SANJAKE — residência e alocação na RX 6650 XT

## Método

Rota 1 do replay, perfil de ensaio em work, sem alterar os saves do perfil principal. Cada horário abaixo corresponde ao sufixo da pasta logs/benchmark/resid-20261221-HHMMSS. Os valores de memória extraídos dos logs estão em MiB. A linha de memória é periódica e também pode aparecer quando o processo cruza o orçamento. As amostras têm intervalos irregulares e sua mediana não equivale à média ponderada pelo tempo. O extrator local logs/resid-work/stats.py delimita a janela entre o início do movimento da câmera e o resultado. Cada resid.csv traz as amostras dessa janela.

O controle 052800 terminou com RUN_OK. O SANJAKE registrou stream pressure desligado. A queda de 7378 para 6448 ocorreu com 5165 em uso, reserva zero. Foram excluídas da comparação de FPS a rota 051729, que coincidiu com compilação, e as rotas 052353 e 052601, encerradas por CLOCK_STALLED.

## Duplicação e retenção

- No controle, poolheap.rs agrupou 644 membros em 1410 contra 1842 se cada membro tivesse sua própria alocação. A diferença calculada pelo layout foi de 432. Os 273 das páginas originais do jogo não são uma meta diretamente aplicável ao D3D12. O caminho AMD usa recursos contíguos. A implementação preserva limites de sobreposição por par e separa formatos incompatíveis na água.
- A categoria de cópias na placa variou de 492 a 557. A linha de shadow.rs às 08:29:20 UTC contabilizou 5843 cópias vivas com 791 no total, zero janelas fora dos buffers e zero cópias numeradas ociosas. São contabilidades com escopos diferentes. Somá-las contaria recursos mais de uma vez.
- Objetos de textura permaneceram em 861 nas sete amostras. O cache de mips sem usuários ficou entre 0 e 1. Não foi demonstrado vazamento nem identidade entre objetos diferentes. O contador de bytes não informa quais texturas ficaram borradas.
- Às 08:29:09 UTC, os heaps continham 695,35 livres, dos quais 17,88 em buffers vazios e 64 em heaps de textura vazios. Uma lacuna em bloco ocupado pode ser reutilizada pelo alocador. Devolver todo o bloco exige esvaziá-lo e aguardar o trabalho associado. A compactação existente já moveu 1513 texturas, 118 MiB acumulados, às 08:29:59, com 85 ocorrências sem espaço. Bytes movidos e devoluções acumuladas não medem economia líquida.

## Ray tracing

Em rt.rs, a atualização em posição exige compatibilidade do nível, suporte a atualização, flags e assinatura da geometria. Uma cópia de compactação usa o tamanho lido da GPU quando disponível. Cópias para o mesmo endereço em modo clone são ignoradas. Preservamos essas condições.

Como evidência histórica, o log em logs/benchmark/debug-native-r1-20261219-024720 contém 36 intervalos de diagnóstico com 2479,88 MiB de entrada e 1215,50 MiB de saída agregados nas cópias de compactação de estruturas. As taxas impressas para conversão em clone por falta de flag ou tamanho foram 0,00. Os contadores agrupam estruturas e não medem exclusivamente BLAS. Também foram 0 MiB estimados de texturas colocadas com memória original não mapeada e 0 MiB de cópias auxiliares de profundidade nunca solicitadas em cada leitura. O censo amostra uma em 16 texturas colocadas. Não verificado para o binário atual com esses contadores detalhados.

## Alterações

- cardmem.rs publica o estado do orçamento a cada atualização da consulta existente, sem incluir outra consulta no caminho de submissão.
- sparse.rs usa a janela curta já existente, 500 ms em vez de 30 s, também acima da meta de VRAM com redução de qualidade desligada. Antes de desmapear, confirma que o trecho ainda está mapeado, sem usuários e com o mesmo início de ociosidade. Os blocos voltam após o término da submissão.
- texheap.rs permite reduzir a reserva de dois blocos vazios pelo excesso sobre a meta. Preserva o tempo mínimo configurado e a seleção do bloco vazio mais antigo. Não libera blocos com recursos vivos.
- Testes locais em logs/resid-work/tests.txt e extra.txt. Passaram 27 testes de memória e 17 de layout e RT.

## Eventos do Windows

Em 052601, o DXGI aceitou 1024 e reportou 1024 reservados quando o orçamento caiu de 7378 para 6447 com uso de 5031. O evento 366 do DxgKrnl para o PID 23704 registrou a faixa de prioridade de 2 para 1 e a visibilidade de 0 para 0. Não atribuímos uma causa à troca de faixa. Os cabeçalhos das capturas de 052353 e 052601 registraram perdas de eventos. Os eventos de transferência com PID 4 são do sistema e não identificam sozinhos o proprietário da alocação. Os ensaios seguintes usam filtro por ID ou rodam sem ETW.

## Resultado final

Na execução filtrada 054259, o leitor local de ETW retornou sucesso e zero eventos perdidos. O PID 13612 registrou 48533 eventos VidMmMakeResident e nenhum VidMmEvict sob seu próprio PID. No sistema, houve 9787 EvictAllocation, 3227 VidMmEvict e 162 PagingOpVirtualTransfer com 73,94 MiB de transferências no PID 4. Estes eventos têm semânticas diferentes e não devem ser somados. O evento 366 confirmou a transição 7378 para 6604 com a faixa 2 para 1 e visibilidade inalterada também sem reserva. Não verificado o proprietário das alocações evictadas. SANJAKE_ALIAS_PACK_BEST=1 continuou em 1410 MiB e ficou desligado no uso normal.

As execuções 053841 e 054552 também foram descartadas por CLOCK_STALLED. As três rotas abaixo terminaram em RUN_OK sem ETW. A reserva foi testada sobre o código anterior à mudança de limpeza. Cada coluna representa uma execução. O par final foi executado em sequência.

| Métrica | Controle 054824 | Limpeza 055058 | Reserva 054022 |
|---|---:|---:|---:|
| Orçamento mediano durante o percurso (MiB) | 6629 | 6630 | 6630 |
| Uso local DXGI mediano (MiB) | 6390 | 6326,5 | 6394,5 |
| Uso compartilhado mediano (MiB) | 1362 | 1320 | 1350,5 |
| Estruturas RT ociosas, mediana (MiB) | 132 | 75,28 | 130,34 |
| Páginas ociosas totais, mediana (MiB) | 232,25 | 268,13 | 381,81 |
| Páginas ociosas totais, máximo amostrado (MiB) | 674,38 | 546,69 | 563,94 |
| Heaps de textura vazios, mediana (MiB) | 40 | 72 | 56 |
| Texturas em streaming, mediana (MiB) | 916 | 713,5 | 746 |
| Cópias de memória na placa, mediana (MiB) | 604 | 604 | 572 |
| Objetos de textura, mediana (MiB) | 862 | 865 | 861,5 |
| FPS médio | 33,2 | 34,3 | 34,3 |
| 1% low | 11,4 | 11,2 | 9,5 |
| 0,1% low | 7,5 | 5,4 | 3,9 |
| P99 de quadro em ms | 68,65 | 62,26 | 63,34 |
| Pior quadro em ms | 153,85 | 200 | 434,78 |
| Pico de VRAM da sessão em GB segundo o harness | 6,83 | 6,83 | 6,82 |

Em 055058, nas duas amostras acima da meta de VRAM, os heaps de textura vazios marcavam zero. A política permite manter blocos vazios quando a placa está abaixo da meta. Em 054824, houve 56 MiB vazios na leitura de uso 6669, acima do orçamento de 6629.

O uso DXGI mediano caiu 63,5 MiB no par final. O volume em streaming caiu 202,5 MiB e a mediana das páginas ociosas totais aumentou. A observação não estabelece economia líquida com qualidade igual. Os piores quadros merecem atenção. Não verificado se a mudança reduz o atraso visual durante a condução. Para separar seleção de mips e atraso de publicação, o próximo diagnóstico útil é registrar por textura a banda solicitada, as leituras pendentes, a publicação do descriptor e o primeiro quadro de uso, sincronizados com vídeo do trajeto.

O executável instalado e target/release/sanjake.exe foram conferidos com SHA-256 3BCBBFC5B8D157D61EDA0CF573A12060938E41CA329EEA603707CC6C531363E7. O código temporário de reserva foi retirado. O arquivo host.rs coincide byte a byte com a cópia anterior ao experimento. O original está guardado em logs/resid-work/sanjake.exe.
