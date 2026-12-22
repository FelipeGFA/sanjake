# Pengvin no SANJAKE para Windows

## Como testar

Use a rota 1 no mesmo perfil, com o mesmo RT, resolução, orçamento e qualidade. Separe a primeira execução após recompilar caches. Registre o orçamento DXGI durante cada execução. Para avaliar o atraso das texturas, compare o intervalo entre parar no mesmo local e a publicação dos mips finos. FPS médio sozinho não mede esse intervalo.

| Variável de ambiente | Efeito |
| --- | --- |
| SANJAKE_CITY_DETAIL=1 | Restringe a redução configurada de mips ao grupo 5 e ajusta a prontidão do slot. Com redução zero, o teste não comprova o efeito visual do corte. |
| SANJAKE_PAGER_PREGROW=1 | Ativa a preparação de páginas em segundo plano. Acompanhe o commit do processo. |
| SANJAKE_MIP_SPILL=1 | Tenta criar texturas elegíveis na RAM acima do alvo de VRAM, com retorno ao alocador normal se a criação falhar. Verifique a latência antes de adotar. |
| SANJAKE_SHARE_SHOWN=0 | Desliga o reaproveitamento de texturas ainda exibidas para comparação. |
| SANJAKE_PARALLEL_FEED=1 | Ativa a cópia paralela do heap em transferências a partir de 512 KiB. |
| SANJAKE_FG_RATE_GUARD=1 | Pausa a geração de quadros abaixo de 30 FPS por três segundos e retoma acima de 40 por dois segundos. Requer FG ativo. |

Teste uma variável por vez. Remova a variável do ambiente antes de iniciar o próximo processo para restaurar o padrão.

## Implementação

* O DirectStorage usa o libdeflate do projeto e limita a concorrência de descompressão durante a simulação, com liberação quando há espera. O BCPack já usava fast-bcpack. A referência congelada usa LF para manter a identidade do cache estável em checkouts do Windows.
* O diagnóstico de releituras simula capacidades de 128, 512, 1024 e 2048 MiB. Esses valores representam cenários de comparação, sem reservar esses volumes em RAM.
* O gerenciador de mips distribui handles e leituras entre 64 partições. O índice de texturas compartilhadas continua sincronizado. As filas de descarte distinguem o heap da placa e o de sistema. A classificação pelo heap não mede paginação do WDDM.
* O pager separa a retirada das páginas da devolução ao Windows. O staging preserva o pico recente em janelas de 300 segundos e reduz a retenção sob pressão. O orçamento da placa tem cache de 16 ms.
* A atualização de descriptors filtra índices por contadores atômicos. Um bitmap de dois níveis identifica blocos de 2 KiB que exigem verificar sobreposição. A cópia usa os intervalos escritos e o pool de trabalho para lotes grandes.
* A compilação usa filas com prioridades, histórico de custo e controle após frames lentos. A preparação de geometria e instâncias por compute já existia. O lote de RT reutiliza memória temporária e subaloca resultados de pós-processamento.
* O ajuste de distância de objetos valida as quatro cópias das configurações antes da escrita. O perfil de qualidade continua sob controle do usuário.

## Limites da equivalência

O SANJAKE já cria alvos fora do pool em memória DEFAULT. A política automática de compartilhamento considera orçamento DXGI abaixo de 10 GiB, enquanto o critério citado para o Pengvin usa capacidade física de 14 GiB. Os critérios são diferentes. A compressão física do driver exige medição própria.

As interfaces específicas de Linux, Mesa e Vulkan não foram incorporadas ao executável D3D12. O controle de páginas e os índices de atualização usam os mecanismos do SANJAKE. O teste de rota não identifica sozinho evicções do WDDM ou a causa do atraso visual.

## Validação local em 21 de dezembro de 2026

O launcher executou o replay da rota 1 no perfil isolado. Os identificadores apontam para as pastas em `logs/benchmark`. A coluna de preparação é a média aritmética das amostras de 60 frames de `preparing fed heap` entre o início da rota e BENCH_RESULT. A contagem de frames acima de 100 ms vem de BENCH_RESULT.

| Execução | FPS | 1% low | 0,1% low | Acima de 100 ms | Preparação em ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| preport-20261221-165710 · versão anterior | 33,8 | 11,4 | 6,1 | 3 | 2,681 |
| pengvin-20261221-164651 · paralela | 31,5 | 6,3 | 3,9 | 22 | 6,167 |
| pengvin-20261221-164953 · paralela repetida | 33,1 | 5,8 | 2,4 | 17 | 4,762 |
| pengvin-20261221-165429 · paralela, cidade, páginas e RAM | 32,4 | 7,8 | 2,7 | 9 | 5,298 |
| pengvin-20261221-170538 � release final sequencial | 32,8 | 11,4 | 6,6 | 5 | 2,542 |

Descartei pengvin-20261221-165233 por CLOCK_STALLED. O relógio da rota parou aos 14,58 s. As opções combinadas foram solicitadas no ambiente do processo. O relatório não comprova quantas texturas foram aceitas pelo heap de sistema.

O orçamento DXGI amostrado durante as rotas válidas acima variou entre 6.496 e 6.610 MB. Nas quatro primeiras rotas da tabela, as amostras de budget_refusals_total ficaram em zero. Isso não exclui atrasos em categorias internas do jogo. A versão anterior foi medida após as primeiras execuções do port e o conteúdo dos caches não foi congelado. Os resultados permitem comparar essas sessões, sem atribuir causalidade a uma mudança individual.

## Decis�o para o build

O pool de c�pia permanece dispon�vel por op��o. Com c�pia sequencial, o 1% low voltou a 11,4 FPS e a prepara��o ficou em 2,542 ms nas 33 janelas. A m�dia ficou 1 FPS abaixo da refer�ncia. O pico de VRAM foi 6,57 GB contra 6,49 GB na refer�ncia. Sem evid�ncia de ganho l�quido de FPS ou redu��o do pico de VRAM. Falta validar visualmente o carregamento de texturas em movimento e medir a prote��o de FG com gera��o ativa.

SHA-256 de bin/sanjake.exe e target/release/sanjake.exe na valida��o final
`3C44290F9A55F2A0FF35681659E1D2E0F0FDB50B85FA54AEC36FC7FF7A351347`

Testes de sanjake, core, formats, gpu e hle em logs/port-final-tests.txt. Foram 1.171 aprovados, 42 ignorados e zero falhas. O check com diagnostics foi realizado antes da altera��o final de sele��o da c�pia.
