# Otimizações do Vodka, Clancy e VIctory Bogdy no SANJAKE

Bases consultadas nesta integração

- [Vodka 0.8.1, da4549a](https://github.com/skuza-oss/vodka/tree/da4549a)
- [Clancy 1.11.0, 5f75983](https://github.com/ka1qux/clancy-larp/tree/5f75983)

Os hashes abaixo identificam as implementações de origem. As adaptações preservam as APIs e os limites locais indicados em cada linha.

| Origem | Caminho no SANJAKE | Mudança |
|---|---|---|
| Vodka `b867175`, `68bff35` | `shadow.rs`, `watch.rs`, `host.rs` | Reutilização limitada de listas de escrita por thread, hash de intervalos, reserva de espaço para submissões e limpeza de vínculos de diagnóstico. |
| Vodka `be442fa` | `texevents.rs` | Um filtro com contadores evita adquirir o bloqueio do registro para descritores ausentes. Colisões ainda passam pelo registro. |
| Vodka `a389ba2`, Clancy `0c73d52` | `resource.rs`, `mips.rs` | Até 4.096 layouts de CPU compartilhados e 32 cálculos de upload por thread. O alinhamento de cada alocação continua separado. |
| Vodka `7971c01`, `c21b51c` | `dstorage.rs`, `pager.rs` | Leitura direta em buffers privados de mip. A cópia intermediária continua nos endereços protegidos do jogo. Slots com escrita em curso aguardam antes de voltar ao uso. |
| Vodka `a39824e`, `3377e4e` | `mips.rs` | Máscaras por fatia para acompanhar níveis completos. O mip inicial legível pela CPU é reorganizado uma vez nos formatos compatíveis. |
| Clancy `d7ae279`, `0e62956`, `7963242`, `05b4857`, `cbc35cb` | `heaps.rs`, `pieces.rs`, `poolheap.rs`, `cardmem.rs`, `hostmem.rs`, `mips.rs` | Heaps menores para tiles, ajuste de geometria, empacotamento de alvos, acompanhamento do orçamento manual e redução do cache ocioso de mips sob pressão de memória comprometida. |
| Clancy `6c55337`, `d0cf712` | `structure.rs`, `emit/threading.rs` | Na tradução dos shaders, testar condições mais recentes primeiro permite compartilhar subárvores. Se a tabela lotar, a tradução tenta a ordem antiga. A avaliação de desvios recusa conclusões com uma tabela incompleta. |
| Vodka `e4cf540`, Clancy `7ad9b8b`, `9346b15` | `mip_bias.rs`, `indirect.rs`, `list.rs` | Correção da identificação de filtros de comparação, divisão de despachos grandes de rastros e espalhamento de luz e validação de resoluções MSAA. |
| Clancy `6b75e57`, `c571942` | `mvfg.rs`, `dlssfg.rs`, `host.rs` | Retenção de recursos de quadros anteriores até a conclusão dos comandos. Uma espera que expira não autoriza liberar os recursos nem redimensionar a janela. |

## Integração de Clancy, VIctory Bogdy e Vodka sobre 536c405

| Origem | Adaptação no SANJAKE |
| --- | --- |
| Clancy 194d4397 e 43b9be3c | Após mover pelo menos uma textura, a compactação deixa de iniciar novos movimentos ao atingir 1 ms. A ordenação anterior e o término de um movimento em andamento ficam fora desse limite. |
| Clancy f3b39c34 | Os testes de DirectStorage mantêm a alocação de destino viva durante o uso do endereço. A mudança se limita aos testes. |
| VIctory Bogdy 2318db0, refill de otormund a25f70de7d | Apenas no pool de upload, uma thread cria o heap e as demais voltam a consultar o espaço. Em reentrada ou após 2 s de espera sem espaço, o chamador pode alocar um buffer individual. `SANJAKE_HEAP_GROW_ONE=0` desativa a coordenação. |
| VIctory Bogdy 2318db0, zeroretry | Se a criação do buffer de zeros de 64 KiB falhar, a próxima tentativa pode ocorrer no quadro seguinte. Aplica-se a todos os adaptadores. O primeiro sucesso permanece em cache. |
| Vodka d00d4e7b e manifesto de 330ec304 | Alterar a opção de DualSense ou os caminhos de DLSS, INT8, Streamline, FSR e XeSS preserva as entradas de aquecimento de pipelines. |
| Vodka c73e2333 | Barreiras D3D12 nos buffers de origem delimitam as cópias de volta à CPU, inclusive quando um shader acabou de escrever os dados. |

## Ports arquiteturais de Vodka, Clancy e VIctory Bogdy

| Origem | Caminho no SANJAKE | Mudança e chave de controle |
| --- | --- | --- |
| Vodka (`values.rs`) | `opt/values.rs`, `opt.rs`, `lower.rs`, `shader_cache.rs` | Value Placement tardio em compute shaders AMD (`SANJAKE_PLACE_VALUES`, padrão ligado), com verificação de pico de escalares vivos e máscaras de lane locais em RDNA 2; mantém o caminho medido para `CS_ScreenProbes_ActivateRays` (`39f0e9aeb156a61c`) e máscaras locais nos dois shaders de cache de irradiância em RDNA 2 (`a53a7977fe762268`, `5a51983c7d66607b`). |
| Clancy (`licm.rs`) | `opt/licm.rs`, `opt.rs`, `lib.rs` | Loop-Invariant Code Motion (`SANJAKE_SHADER_LICM` e `SANJAKE_SHADER_LICM_CBUF`, padrão ligado), preservando variáveis privadas mutáveis (`private_global`, como `loop_stuck`) dentro do loop. Caso surja regressão em sombras direcionais (investigada no Clancy 2.0, `329f0406`), desative com `SANJAKE_SHADER_LICM=0`. |
| Clancy (`1cb4c2fa`) | `by_hash.rs`, `by_hash/code.rs`, `by_hash/whole.rs`, `shader_replace.rs`, `apps/sanjake/build.rs`, `shaders/replace/shadow_atlas.hlsli` + 7 `.compute.hlsl` | Layout de host do Shadow Atlas (`SANJAKE_SHADOW_ATLAS=1`, opt-in para não quebrar pastas antigas sem `atlas-host/`, exigindo os 7 shaders compatíveis juntos aos 2 escritores traduzidos) e pré-passes de reflexos wave-wide (`SANJAKE_SSR_WAVE_WIDE`, padrão ligado). |
| VIctory Bogdy (`amd_branches.rs`) | `opt/amd_branches.rs`, `opt.rs` | Dobramento do teste repetido de contagem no shader de skinning (`dd24ff46af3ae6ee`) em AMD sem alterar o join do skip; normalização de branches negados (`branch_on_plain_conditions`) preservada e reexecutada após Value Placement. |
| Clancy (`stripes.rs`) | `descriptor/host/stripes.rs`, `descriptor/host.rs`, `pipeline/manifest.rs` | Sincronização de descritores por heap configurável (`SANJAKE_DESCRIPTOR_STRIPES=0\|1\|2`: 64, até 1.024 ou até 16.384 locks em cache lines separadas). Runtime-only. |
| VIctory Bogdy (`framespan.rs`, `amd_upload.rs`) | `host/framespan.rs`, `host/amd_upload.rs`, `host.rs`, `pieces.rs`, `pipeline/manifest.rs` | Medição do tempo real da fila gráfica por timestamps da GPU (`SANJAKE_AMD_GPU_SPAN=1`, AMD Windows, fora do Wine) e opções de upload/geometria AMD (`SANJAKE_AMD_UPLOAD_HEAP`, `SANJAKE_COPY_ON_GRAPHICS`, `SANJAKE_WHOLE_GEOMETRY`, `SANJAKE_GPU_UPLOAD`). Todas runtime-only e opt-in. |

## Configuração e limites

As [variáveis de ambiente](environment-variables.md) documentam os padrões. Para comparar com o comportamento anterior em placas com orçamento baixo, desative separadamente `SANJAKE_SMALL_HEAPS` e `SANJAKE_COMMIT_PRESSURE`. O ajuste manual de geometria, o empacotamento adicional e o acompanhamento do orçamento manual são opcionais.

### Inicialização, shaders e renderização

- **Compilação temporária do Vodka** (`d349171`). Com um manifesto válido e preenchido, a fila de inicialização pode ganhar threads até o limite de 24 processadores lógicos. A decisão usa a menor folga entre RAM física e memória comprometida. As threads adicionais saem ao terminar a espera inicial ou quando mais de oito pipelines precisam de compilação sem cache. Um número de threads escolhido manualmente ou o limite automático AMD impede essa expansão. Em AMD, o padrão continua em até oito threads.
- **Memória de shaders do Clancy** (`4240bdd`, `94cc52d`). O SANJAKE já separava os metadados em `OnceLock` do DXIL compartilhado. Agora a liberação também acontece ao concluir o aquecimento completo. A cada ciclo de progresso, o código verifica a recuperação dos bytes antes de liberá-los e pausa após atingir 64 MiB ou 20 ms, ao terminar o shader atual. Pipelines em uso preservam as próprias referências. Uma falha posterior de leitura permite traduzir de novo a partir do contêiner original.
- **Iluminação e espelhos do Vodka** (`7fc1ea0`). O escalonador distribui as tarefas de gravação entre as threads disponíveis. A iluminação pode ser dividida em até quatro partes, com sincronização das dependências. A segunda parte recebe os pesos de filtragem do espelho da mesma execução. A divisão da fase 11 também foi portada. A instalação verifica a versão retail 1.0.2.1 e as assinaturas dos pontos de intervenção.
- **Profundidade do Clancy** (`6b75e57`, `ac865d3`). O MVFG usa as dimensões dos vetores de movimento e ajusta a profundidade em um passe separado quando as dimensões diferem. Se o passe não puder ser criado, o contexto mantém a resolução de profundidade original. O dimensionamento dos outros geradores permanece inalterado.
- **Heaps vazios de textura** (`c3da859`, `cbc35cb`). O alocador mantém blocos vazios para reutilização e libera os mais antigos acima do limite. Sob pressão de memória comprometida, o limite cai para o equivalente a dois blocos. Esse valor limita a retenção e não implica pré-alocação.

Para isolar os efeitos durante a comparação, use `SANJAKE_LIGHTING_SPLIT=0` para a iluminação, `SANJAKE_P11_SPLIT=0` para a fase 11, `SANJAKE_SUBRENDER_LPT=0` para o escalonador, `SANJAKE_MVFG_MOTION_GRID=0` para a grade do MVFG e `SANJAKE_SHED_DXIL=0` para manter o código em memória. Altere uma variável por vez.

## Validação dos quatro ports adicionais

`cargo build --release --locked -p sanjake` gerou `target/release/sanjake.exe` em 5 min 28 s, com avisos. O comando `git diff --check` terminou com código zero e avisos de finais de linha.

`cargo test --locked -p sanjake-gpu -p sanjake-hle -p sanjake --lib --bin sanjake --no-fail-fast -- --test-threads=1` concluiu com 981 aprovações, nenhuma falha e 36 testes ignorados.

| Suíte | Aprovados | Ignorados | Cobertura relevante |
|---|---:|---:|---|
| Aplicação | 68 | 1 | Assinaturas da versão, agendamento, sincronização de iluminação e transferência dos pesos dos espelhos |
| GPU | 621 | 30 | Compilação do passe de profundidade, dimensões de entrada, limites de paralelismo, liberação de DXIL em lotes e orçamento dos heaps vazios |
| HLE | 292 | 5 | Integração da camada de execução e armazenamento |

Esta rodada não executou a suíte independente de `sanjake-shader`. As três falhas de DXIL registradas abaixo continuam em aberto. A compilação do passe de profundidade do MVFG é um teste separado da validação dos shaders de coordenadas baricêntricas.

## Validação da primeira integração

`cargo build --release --locked -p sanjake` concluiu com avisos. A execução de `cargo test --locked -p sanjake-gpu -p sanjake-hle -p sanjake-shader --lib --no-fail-fast -- --test-threads=1` produziu os seguintes resultados.

| Suíte | Aprovados | Falhas | Ignorados |
|---|---:|---:|---:|
| GPU | 613 | 0 | 30 |
| HLE | 292 | 0 | 5 |
| Shaders | 240 | 3 | 11 |

As três falhas ocorreram em `emit::bary_gs::tests`. O validador DXIL rejeitou a seção `Pipeline State Validation`. Os executáveis de teste anteriores `sanjake_shader-1311ae2e7601f412.exe` e `sanjake_shader-ff3dd0c88178203c.exe` reproduziram os mesmos três erros. Em uma execução intermediária, três testes de áudio XMA falharam. Todos passaram na execução integrada.

## Streaming durante a condução

O registro local `logs/benchmark/shadow-warm-r1-20261219-103840/game.log` é anterior a esta correção. A RX 6650 XT informou 8.146 MiB dedicados. Em uma amostra, o uso local chegou a 7.055 MiB e o orçamento DXGI era 6.531 MiB. O orçamento interno estava em 6.506 MiB e a meta de alocação em 5.725 MiB. O indicador antigo de limite manual também aparecia durante a recuperação gradual do orçamento. O novo registro distingue essa situação e inclui orçamento DXGI, uso e limite para redução de detalhe.

O SANJAKE agora preserva a margem de alocação e usa a margem do Vodka para decidir quando reduzir o detalhe distante. A recuperação normal passa de 450 para 150 quadros por nível. Se a pressão voltar logo após a recuperação, a espera aumenta. O perfil de 8 GB deixa de impor perda permanente de um mip. A seleção manual continua disponível.

As adaptações do Vodka para condução incluem filas compartilhadas e limitadas para criação e preparação de texturas, leitores auxiliares sob demanda em CPUs menores, prioridade temporária para leituras antigas, compilação solicitada e atualização de tabelas. Na primeira falha de leitura por erro 1450 do Windows, o cache de dados descompactados libera suas referências e a leitura continua a partir do primeiro byte pendente. As novas tentativas têm limite.

Após as mudanças de streaming, passaram 628 testes de GPU, 294 de HLE e 27 do launcher. Houve 38 testes ignorados e nenhuma falha nessas três suítes. Não houve nova medição da rota.

## Validação em hardware pendente

Compare a mesma rota e o mesmo save antes e depois, mantendo resolução de saída, efeitos, geração de quadros e estado do cache equivalentes. Registre separadamente FPS renderizado, tempo mediano e percentil 99 por quadro, tempo de GPU, memória local usada e orçamento disponível. Para isolar a escala de renderização, varie só o FSR. Compare também texturas em movimento, rastros, névoa, redimensionamento e alternância da geração de quadros. Descarte trechos com diálogos de salvamento.

O manifesto de tradução precisa ser validado com o corpus do SANJAKE antes de uma publicação. Enquanto a assinatura divergir, a chave do cache depende dos fontes. O primeiro carregamento pode incluir recompilação.

## Vodka 1066fa2

Adaptações da [revisão 1066fa2](https://github.com/skuza-oss/vodka/commit/1066fa2b18151d5fef750e64839d47a477320fbc) sobre a base local.

| Grupo | Aplicação no SANJAKE |
| --- | --- |
| A | Reembolso das leituras canceladas na geração que reservou os bytes e liberação em caso de falha no registro de recursos. |
| B | Leituras independentes por endereço e prioridade para barreiras do DirectStorage. Para isolar cada mudança, use SANJAKE_TEXEVENTS_DEFER_BLOCKED=0 ou SANJAKE_DSTORAGE_BARRIER_PRIO=0. |
| C | Agrupamento das escritas de descritores, pré-leitura e revalidação de slots após movimentação de texturas. |
| D | Alternância entre listas grandes e ordem de chegada. No modo de prioridade sob demanda, o tradutor com lista exigida e espera ativa pode receber prioridade mais alta. |
| E | Cópias de objetos a partir de 64 KiB fora do lock da fila em builds sem diagnóstico. A submissão aguarda os escritores. Deduplicação de snapshots completos consecutivos do mesmo objeto e leitura de regiões conhecidas com fallback protegido. |
| F | SANJAKE_PRELUDE_UPLOADS=1 permite compartilhar a lista de uploads gráficos com objetos elegíveis no lote tardio de até 2 MiB. SANJAKE_QUEUE_COALESCE=1 permite agrupar submissões retidas compatíveis. Ambas desligadas por padrão. O compartilhamento se limita aos uploads, sem juntar gravações arbitrárias do jogo. |
| G | Liberação de arenas inativas pelo mecanismo assíncrono limitado existente e reutilização dos buffers de descompressão. Cache de zlib em disco de até 4096 MiB por padrão, separado do BCPack. SANJAKE_DSTORAGE_STORE_ZLIB=0 desativa o armazenamento de zlib. |

Em **Som e memória → Limite de VRAM**, informe um inteiro em MB a partir de 512. Em branco, o launcher salva card_budget=default e omite --card-budget. O valor limita o orçamento usado pelo gerenciador e não aumenta o orçamento concedido pelo sistema. O orçamento de streaming continua independente. O limite não garante um teto físico de alocação nem um ganho de FPS.
