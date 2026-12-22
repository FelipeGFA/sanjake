# Controle sem geração de quadros e retenção de intervalos

## Condições

Em 21/12/2026, o driver 32.0.21045.35002 e a RX 6650 XT foram lidos pelo registro e pelo CIM. O RDP identificou DDR4, 15,9 GB, heap local de 7,984 GB. O Windows informou CurrentLinkSpeed 4 e CurrentLinkWidth 16. O monitor ADL indicou 8 lanes em repouso. Esses valores são registros brutos. O maior intervalo Win32_DeviceMemoryAddress associado à placa foi 256 MB. Estado efetivo de ReBAR e geração negociada sob carga — Não verificado.

Mesmo ambiente de rota-1.md, VSync 1, xess_fg off. Dados isolados, sem limpeza do cache. O script original ativa SANJAKE_XESS_FG se xess_fg não for off e Get-Xess tiver sucesso. A execução warm-off usou desativação temporária e restaurou o arquivo. A série usa off.ini separado. SHA-256 do options.ini antes e após a série E4E76B1967AF53455285F303499DAFD51F3290F86341C490BEDC760898480CD4.

## Resultados antes da alteração em finals.rs

Executável 1F96C741745BBC693EF06696BA3C9E7437C81AD34B17682B6EBF249CC46725C7. Pastas em logs/benchmark. O motor considera os presents do título após o movimento da câmera. Os FPS apresentados pelo monitor, a latência ponta a ponta e as evicções são dados não verificados.

| Origem | FPS | 1% / 0,1% | P50 / P95 / P99 em ms | >33,33 / >50 / >100 | Uso |
|---|---:|---|---|---|---|
| warm-off-20261221-021051 | 37,5 | 8,7 / 3,4 | 24,52 / 43,79 / 72,58 | 328 / 74 / 8 | Execução isolada |
| series-off-20261221-021440, volta 1 | 35,4 | 4,3 / 0,9 | 25,31 / 44,37 / 67,36 | 323 / 69 / 6 | Excluída por desvio de câmera de 17,69 m |
| Volta 2 | 32,2 | 6,7 / 1,6 | 29,05 / 46,59 / 66,91 | 597 / 73 / 6 | Concluída |
| Volta 3 | 34,4 | 13,8 / 8,3 | 27,91 / 46,03 / 57,24 | 538 / 66 / 2 | Concluída |
| Volta 4 | 32,9 | 15,3 / 12,8 | 29,29 / 47,69 / 57,88 | 607 / 70 / 0 | Concluída |

A sessão terminou em CLOCK_STALLED na volta 5, aos 32,214 s da rota com 154 presents sem avanço. A volta foi descartada. As voltas anteriores têm BENCH_RESULT individuais, mas a sessão completa é inválida para um teste contínuo. O código frame em gameinput/bench.rs depende do jogador disponível e de um novo contador de frame. O log não identifica qual condição impediu o avanço. A proteção continua habilitada.

Nas voltas 2 a 4, as médias das leituras de uso DXGI local foram 6399,6 / 6424,9 / 6458,4 MB, compartilhado 1323,4 / 1391,9 / 1413,4 MB. A categoria de cópias em memória do PC registrou 99,2 / 128,0 / 132,6 MB. Às 05:21:28 UTC havia 96 MB nessa categoria. Crescimento irreversível não demonstrado. O orçamento de streaming não é a memória ocupada.

Em warm-off, às 05:13:06 UTC o diagnóstico registrou 488 ms com 458 ms de fila ociosa e 8 ms de preparação. Às 05:13:58 foram 130 ms, 71 ms descarregando cópias e 30 ms consultando write watch. Na volta 2 da série, às 05:17:20 foram 728 ms com 688 ms ociosos e seis esperas por pipelines, a maior de 349 ms. Durações somadas entre threads podem se sobrepor.

## Reprodução

Na raiz do projeto, LOCALAPPDATA do processo apontando para a cópia em work. Os comandos da série usam cópias do launcher e do harness em logs, com SANJAKE_BENCH_RUNS e contagem de resultados ajustados. O relatório original só lê o último resultado e descarta o conjunto em caso de erro. O extrator preserva somente linhas completas com dados de câmera. A seleção para comparação é feita separadamente.

    ./scripts/run-benchmark.ps1 -Mode replay -Route 1 -Tag warm-off-20261221-021051 -MaxSeconds 900
    ./logs/benchmark/series-off-20261221-021440/run.ps1 -Mode replay -Route 1 -Tag serie-nova -MaxSeconds 900
    python docs/diagnostico-performance/series.py logs/benchmark/auditretry-20261221-020333 logs/benchmark/warm-off-20261221-021051 logs/benchmark/series-off-20261221-021440

Em series.csv, janelas aproximadas pelo final menos a duração arredondada do motor. As médias auxiliares são simples por amostra com timestamp nessa janela, inclusive relatórios móveis que podem incluir frames anteriores. Campos vazios significam Não verificado. Tempos de filas e subcategorias não devem ser somados. Não usar GPU global como utilização exclusiva do processo.

## Captura AMD

    RadeonDeveloperPanelCLI.exe --system-info
    RadeonDeveloperPanelCLI.exe --help=memory
    RadeonDeveloperPanelCLI.exe -m memory -p sanjake.exe --verbose -o route.rmv

Em logs/benchmark/rmv-20261221-022311, capture.py pediu world ao início automático, loaded ao iniciar a câmera, urban e end após 22 e 48 segundos de relógio local. Os nomes são marcadores temporais. A captura não demonstra degradação. O RDP confirmou os quatro snapshots e gravou 16534795 bytes em route.rmv, SHA-256 1DACA59EBA435A202531152B9A31E7E4CBAC24AD6E9298E0B643B76384479A60. ETW incompleto, erro consultando opções do DX9, conexão DX12 confirmada. Não usar o FPS da captura para comparação. Exportação de recursos via interface indisponível nesta sessão.

## Otimização candidata

Em crates/sanjake-gpu/src/finals.rs, refresh chama retain_current sob o mesmo mutex. A lista de intervalos e o BTreeMap estão ordenados. O cursor avança somente até o endereço atual, preservando a geração e as entradas externas. Antes cada entrada interna recomeçava a busca. Para H entradas e F intervalos, o filtro passa de O(H × F) no pior caso para O(H + F). Chamadas em shadow.rs por Refresh e BySize.

    cargo test --locked --offline -p sanjake-gpu --lib finals::
    cargo build --locked --offline --release -p sanjake

Sete testes passaram, um benchmark ignorado. retained_generations_match_full_search compara com a busca anterior. Em logs/audit-20261221-014037, retention.rs foi compilado com rustc --edition 2024 -O. Médias de uma execução sintética com todas as entradas presentes e geração igual, em ns/chamada.

| H = F | Antes | Depois |
|---:|---:|---:|
| 1 | 4 | 5 |
| 8 | 54 | 24 |
| 64 | 1313 | 250 |
| 512 | 73084 | 1420 |
| 2048 | 1360905 | 5630 |

Frequência dessas cardinalidades em gameplay e ganho no tempo de frame — Não verificado.

## Validação de finals.rs

Release de teste D20E92E89650FE5E1CA810094A48491DC5465355B6F63F09D425232E8C9CE9B6 em bin/sanjake-finals.exe durante as medições, depois arquivada nas pastas das sessões. O hash de bin/sanjake.exe permaneceu 1F96C741745BBC693EF06696BA3C9E7437C81AD34B17682B6EBF249CC46725C7. Atenção à sincronização automática em bin/launch.ps1 quando target/release/sanjake.exe é mais recente.

Em logs/benchmark/finals-off-20261221-023213, 225/634 amostras de pipelines recusadas ou acima de 50 ms ativaram a segunda fila com 86732 entradas em pipeline/make.rs. A espera foi de 1483587 ms. Nenhuma volta completa. Relógio parado aos 22,455 s com 118 apresentações. O motor começou outra volta antes do encerramento pelo script.

Em logs/benchmark/finals-off-20261221-025945, o runner temporário contou resultados e falhas até completar quatro tentativas. Conservou CLOCK_STALLED no relatório agregado. Na nova inicialização foram 0/634 amostras classificadas como perdidas e 27945 ms de espera. A causa da diferença no cache não foi verificada.

    ./logs/benchmark/finals-off-20261221-025945/run.ps1 -Mode replay -Route 1 -Tag finals-off-20261221-025945 -MaxSeconds 2700
    python docs/diagnostico-performance/series.py logs/benchmark/finals-off-20261221-025945

O comando de replay exige recolocar a cópia de teste no caminho do runner e escolher uma nova tag para preservar os logs. Voltas 1 e 3 descartadas aos 26,630 s e 9,987 s após 209 e 190 apresentações sem avanço. Resultados individuais do motor em finals.csv, sem desvio máximo de câmera registrado nas duas voltas completas.

| Volta | FPS | 1% / 0,1% | P50 / P95 / P99 ms | >33,33 / >50 / >100 ms | Local / compartilhada MB médios |
|---|---:|---|---|---|---|
| 2 | 32,9 | 8,8 / 3,8 | 29,13 / 47,51 / 66,38 | 553 / 75 / 8 | 6313,5 / 1376,0 |
| 4 | 31,7 | 12,9 / 7,2 | 30,42 / 49,89 / 60,54 | 667 / 89 / 3 | 6296,7 / 1484,3 |

A sessão não valida estabilidade prolongada. Sem ganho comprovado. Antes de outro teste longo, distinguir ausência de callback, jogador indisponível e contador repetido em gameinput/bench.rs. Não substituir o relógio da câmera pelo de apresentação.
Após o teste, o executável candidato em target/release foi arquivado como cargo-finals.exe na segunda pasta da série. O executável anterior foi restaurado em target/release para evitar sincronização automática. A mudança experimental continua no código-fonte.
