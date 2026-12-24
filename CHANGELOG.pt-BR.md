# Registro de alterações

Notas de versão do SANJAKE em português. O histórico anterior à 0.1.1 está em [CHANGELOG.md](CHANGELOG.md).

## [0.1.5] - 2026-12-24

### Adicionado

- **Otimizações do compilador de shaders.** Portados o value placement do Vodka (controle de pressão de registradores RDNA 2 no `ActivateRays`) e os passes pesados de bitcode (`fuse_cbuffer_rows`, `fuse_same_cond_diamonds`, `sink_and_rematerialize`), LICM do Clancy, coalescing de barreiras de memória, dobramento de wave uniforme, simplificação de loops limitados, reflexos wave-wide e layout opcional do shadow atlas, além das transformações de ramificações AMD do Victory Bogdy.
- **Pré-semeadura de pipelines.** Incluídas as chaves de pipelines desenhados (2.403) e quad-mask (283) para o build Series X 1.0.2.1 (`SANJAKE_SEED_PIPELINES=0` para desativar), aquecendo PSOs antes do cache local e eliminando travamentos de compilação.
- **Arquitetura de GPU e runtime.** Adicionados descriptor stripes do Clancy (1.024 locks), medição de frame-span por timestamps da GPU e opções de upload AMD do Victory Bogdy, barreiras restritas de cópia, coalescing de fila, skip de unlocks sem alteração de bytes e detours de CPU do título (CAS add, fast scan, job ring e cache de PSO).

### Corrigido

- **Crescimento de VRAM do Ray Tracing.** Adicionados `SANJAKE_RT_TRIM_LIVE` (ativo por padrão) e liberação de slabs vazios de RT sob pressão de VRAM para evitar acúmulo em sessões longas. `SANJAKE_RT_COMPACT_PREBUILT` fica disponível por ativação explícita (`=1`) com liberação correta de referências COM e limite por quadro.
- **Viés de profundidade D16_S8.** Escala `DepthBias` em 256× quando buffers de profundidade `D16_S8` do título são hospedados como `D24_UNORM_S8_UINT` (`SANJAKE_D16_BIAS=0` para desativar), corrigindo ondulações nas sombras dos faróis.

### Alterado

- **Memória e contenção de locks.** Adotados sharding SplitMix64 para eventos de textura, `RangeSet` paginado sem lock para regiões `WC_HEAPS`/`COHERENT`, ajuste dos heaps ReadBack/Shared e limite do read-pool em máquinas de 16 GiB, além de pular a verificação do `DXCache` da NVIDIA em placas AMD.

## [0.1.4] - 2026-12-22

### Adicionado

- O launcher permite repetir benchmarks com aquecimento opcional. O relatório separa rodadas interrompidas e mostra a mediana e a variação dos FPS.
- Sete rotas do VIrage e comparação de vídeos gravados. As rotas exigem Python 3.11 ou superior. A comparação visual também requer FFmpeg, OpenCV e NumPy.

### Corrigido

- O painel pequeno do F9 agora soma os quadros extras informados pelo XeSS ao FPS do jogo.
- A fila de envio pode acordar quando a última cópia pendente do heap termina. O diagnóstico de quadros longos separa as esperas da iluminação e da fase 11.

### Alterado

- Ajustes no cache do DirectStorage, na distribuição do trabalho entre threads e no temporizador de alta resolução dos quadros.

- Adaptações do [Vodka 0.8.1](https://github.com/skuza-oss/vodka/tree/da4549a) e do [Clancy 1.11.0](https://github.com/ka1qux/clancy-larp/tree/5f75983) para CPU e texturas. O SANJAKE reutiliza layouts de textura, cálculos de upload e buffers temporários. Leituras de mips em buffers privados dispensam uma cópia.
- Com orçamento baixo de VRAM, os tiles passam a usar heaps dedicados de 16 MiB. Quando o limite de memória comprometida do Windows se aproxima, o cache de mips ociosos diminui. Novas opções controlam blocos de geometria, compartilhamento de memória e orçamento manual.
- A tradução de shaders tenta primeiro a condição mais recente e repete na ordem original se a tabela lotar. Passes grandes de rastros e espalhamento de luz são divididos. Ajustes na resolução de MSAA, no filtro de viés de mip e na retenção dos recursos da geração de quadros.
- Adicionadas threads temporárias de inicialização com cache aquecido, liberação gradual de DXIL, reutilização de heaps vazios, iluminação dividida com preservação do filtro dos espelhos e um passe independente de profundidade para o MVFG.

## [0.1.3] - 2026-12-19

### Alterado

- A barra de Jogar mostra os ajustes gráficos e a geração de quadros quando ativa. Os modos de upscaling mostram a resolução interna para a saída escolhida.
- As seções do launcher ficam abertas e as opções individuais voltam a usar listas suspensas. As categorias de Ajustes ficam no topo e Jogar permanece acessível durante a rolagem fora do Início.
- A tela inicial do launcher agora permite escolher Xbox Series X/S, resolução, método e qualidade do upscaling e geração de quadros.
- O streaming mantém o limite total original e ajusta as categorias por padrão. Texturas reutilizadas permanecem mais tempo em cache e a pressão de memória nas placas AMD limita a retenção. As estruturas móveis do ray tracing voltam a ser atualizadas a cada quadro para manter as sombras alinhadas. Com orçamento abaixo de 10 GiB, a geometria usa blocos menores e as cópias opcionais deixam mais espaço para streaming. O FSR 4 usa a exposição do jogo. Adaptação do VIctory Bogdy 2.5.0 e do comportamento observado na versão 2.7.0.
- O limite de tempo do benchmark exclui a espera inicial pelas pipelines. O teste aguarda a liberação dos controles antes de enviar Enter uma vez.

## [0.1.2] - 2026-12-19

### Adicionado

- **Atualizações do launcher.** **Suporte → Atualizações** mostra a versão instalada, procura uma release mais nova no GitHub ao abrir (a opção **Versões de teste** inclui pré-releases) e, quando há uma, oferece **Atualizar para vX**: baixa o zip do Windows, confere o SHA-256 publicado, instala por cima da pasta de release mantendo saves, configurações, cache, mods e DLLs baixadas, e oferece reiniciar o launcher. Pasta de código-fonte não é sobrescrita.

### Alterado

- Adiciona a política opcional do Vodka (`SANJAKE_NATIVE_STREAM_POOL=1`) para preservar o limite total original e ajustar os limites por categoria. Orçamentos explícitos e gerenciados têm prioridade.
- Ajusta os limites por categoria conforme o orçamento de streaming, reutiliza espaço disponível nos heaps de texturas após recusas e antecipa pequenas famílias de shaders no primeiro desenho.
- Use `stream_pressure = 0` no options.ini para preservar o detalhe solicitado em todas as distâncias sob pressão de memória. Isso pode aumentar o uso de VRAM.
- A pressão de streaming preserva a faixa de textura mais próxima, inclusive nas pistas. A escolha manual de detalhe continua valendo.
- Experimento desativado por padrão após regressão na rota 1. Com `SANJAKE_ADAPTIVE_HEAPS=1`, os heaps de buffers se ajustam à VRAM disponível. Após pressão de memória, o streaming espera um segundo de folga contínua antes de voltar a crescer.
- Use `rt_minimize = 1` no `options.ini` para solicitar estruturas estáticas de ray tracing menores. Isso pode aumentar o custo por raio. O streaming reserva 12% ou pelo menos 512 MiB abaixo de 7.680 MiB de orçamento local.
- Cortes no orçamento da VRAM têm efeito imediato. Após um corte, a recuperação começa em três segundos e sobe até 512 MiB por segundo. Placas com pouca VRAM liberam heaps ociosos em cinco segundos e usam blocos menores de streaming.
- A retenção de pipelines pausa abaixo de 4 GiB de memória disponível para comprometimento. Use `SANJAKE_KEEP_DRAWN_PIPELINES=0` para desativá-la e `SANJAKE_RT_MINIMIZE=1` para testar estruturas estáticas menores de ray tracing.
- A espera de paginação verifica periodicamente a conclusão da GPU. Barreiras restritas de cópia voltam a exigir ativação explícita.
- Sob pressão, blocos esparsos ociosos são liberados mais cedo e o streaming deixa de ampliar o orçamento acima do alvo.
- Os shaders de ray tracing corrigem distâncias iniciais negativas e limitam a busca a 4.095 candidatos por raio. Isso pode alterar interseções em cenas densas.
- A tradução de shaders AMD preserva leituras uniformes da primeira lane no Windows e trata NaN e infinito antes da RDNA 4. A primeira execução recompila o cache de shaders.
- O Series S inicia com até 2.000 MiB de orçamento automático de streaming em Radeon de 7 a 8 GiB. O ajuste manual continua prioritário. Em CPUs com até 12 threads, a Radeon pode receber lotes independentes menores mais cedo.
- A reprodução de benchmark não força mais salvamentos síncronos (`SANJAKE_ASYNC_SAVES=0`) por padrão; um valor explícito continua valendo. Relatórios de reproduções bloqueadas ou incompletas (`STOPPED`, `EXITED`, `CLOCK_STALLED`, `TIMEOUT`, `GPU_FAILURE`) omitem o FPS de gameplay em vez de calcular a média com quadros de uma câmera bloqueada.
- Os logs de benchmark registram entrada e retorno das chamadas de salvamento com tamanho dos blobs, espaço calculado, cota restante e HRESULT, sem o conteúdo dos saves.
- **Notas de versão vêm do changelog.** O workflow de release monta o corpo da GitHub Release a partir de `CHANGELOG.md` e `CHANGELOG.pt-BR.md` e falha antes de compilar se a seção da tag faltar; o CI confere a versão atual.

### Corrigido

- O botão Jogar agora reconhece pastas do jogo com acentos ou colchetes no Windows PowerShell 5.1.
- Jogar agora informa falhas na inicialização e mantém o launcher aberto se o jogo não iniciar ou encerrar no primeiro segundo.
- O benchmark automático envia Enter uma vez. Heaps mapeados compatíveis passam a respeitar `SANJAKE_HEAP_DIRECT=1`.
- Uma reprodução de benchmark cujo relógio da rota para enquanto os quadros continuam sendo apresentados agora termina rapidamente como `CLOCK_STALLED`, em vez de rodar até o tempo limite do harness.
- **Qualidade baixa de texturas ao dirigir.** Portadas correções de streaming dos forks de referência: o observador de níveis carregados agora percorre todas as texturas pendentes em lotes rotativos em vez de só os 256 endereços menores, então endereços mais altos não ficam mais presos a mips grosseiros; um pool de streaming cheio sem recusas agora conta como calmo, para a pressão voltar ao normal depois de um pico (`SANJAKE_STREAM_FULL_POOL_CALM=0` restaura a regra antiga); recusas de orçamento absorvidas pelo orçamento elástico não contam mais como falta, e a placa acima do orçamento de VRAM agora eleva a pressão para evitar paginação do Windows; uma mudança incompleta de mip no lugar não substitui mais uma textura completa. Texturas de mip recém-mantidas ficam protegidas dos cortes do cache em placas AMD com orçamento de 12 GiB ou mais (`SANJAKE_TEX_KEEP_RECENT`, piso `SANJAKE_TEX_KEEP_FLOOR_MB`).
- **Texturas borradas com upscaling.** `SANJAKE_MIP_BIAS` / `mip_bias` (Ajustes → Imagem, `auto`, `auto-soft` ou um número) agora chega de fato aos samplers criados pelo título e acompanha a escala de renderização ativa do DLSS/FSR; antes o caminho estava desconectado e resolvia sempre para zero.
- **Modelos presos em LOD baixo.** `object_detail_distance` agora aparece na página Imagem do F10 e é mantido a cada quadro contra as gravações do início de LOD do título, então a distância de detalhe escolhida não é mais substituída pelos valores 1,0/0,0 do título. Portado do larp/clancy-larp/kelvaroq.
- O launcher evita que a velocidade da câmera reduza o detalhe das texturas em carregamento nas versões compatíveis. Use `no_speed_drop = 0` no `options.ini` para restaurar o comportamento original. A pressão de VRAM ainda pode reduzir o detalhe.
- **Perfis do launcher deixavam ajustes do PS5 Pro para trás.** Escolher Desempenho, Equilíbrio, Qualidade, Leve, Balanceado, Alto ou Para este PC agora restaura para o padrão do título as chaves gráficas definidas pelo perfil PS5 Pro (iluminação global, reflexos, água, BVH, sombras por ray tracing, tesselação e o restante) antes de aplicar o perfil, em vez de manter os valores mais pesados do PS5 Pro.

### Observações

- A validação na RX 6650 XT não mostrou ganho repetível do agrupamento de escritas do heap em Desempenho ou Qualidade; esse agrupamento foi revertido.

## [0.1.1] - 2026-12-18

### Adicionado
- **Gravação, reprodução e relatório de benchmark.** Em **Suporte → Benchmark**, **Começar benchmark** abre o jogo com o preset atual, grava a rota da câmera e mede quadros e memória; o resultado é salvo quando o jogo fecha ou quando a duração escolhida termina. **Reproduzir benchmark** reproduz uma rota gravada no motor. O relatório mostra FPS médio, 1% low e 0,1% low, tempos de quadro, uso de RAM/VRAM e uso da GPU, e aparece no launcher assim que o jogo fecha.
- **FSR 4.1 modificado (INT8).** Em **Ajustes → Imagem**, a linha **Versão do FSR** ganhou um menu com todas as versões modificadas publicadas no repositório OptiScaler Extras (RX 6000 / RX 7000, Exact / Lossy, Lite / Full), com a mais nova compatível marcada como recomendada. O download confere o SHA-256 publicado pelo GitHub, instala o DLL em `bin\fsr-modified`, seleciona automaticamente e mostra como baixado e em uso. Modificado e padrão são exclusivos: escolher **Desativado (FSR padrão)** ou qualquer versão padrão desativa o modificado, e o botão de download mostra **Baixado** quando aquela versão modificada já está em uso.
- **Download da geração de quadros Intel XeSS.** A verificação de componentes em Suporte oferece **Obter** quando os DLLs de geração de quadros do XeSS estão faltando: baixa o SDK 3.0.2 da Intel (~77 MB), confere o SHA-256 e a assinatura Authenticode da Intel e instala `libxess_fg.dll` e `libxell.dll` em `bin\xess`. O `tools\fetch-deps.ps1` e o pacote de release também incluem a pasta `xess`.
- **Opção de filtragem anisotrópica 16x.** Em **Ajustes → Imagem → Filtragem anisotrópica 16x**, a opção vira um interruptor simples (desligada por padrão mantém a filtragem do jogo, 2x–8x; ligada força 16x com pequeno custo de GPU).

### Corrigido
- **Arquivos de configuração do launcher com texto acentuado.** A comparação de chaves em `options.ini`, `launcher-ui.ini`, `settings.ini` e `bindings.ini` não corta mais um caractere UTF-8 no meio, o que podia fechar o launcher quando comentários ou cabeçalhos tinham acentos.

### Observações
- O DLL modificado do FSR é um build de terceiros não assinado do OptiScaler Extras; não use em jogos online com anti-cheat.
- A geração de quadros Intel XeSS é baixada sob demanda da release oficial da Intel e não vem incluída por padrão.
