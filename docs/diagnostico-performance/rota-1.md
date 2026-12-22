# Rota 1 — 21/12/2026

RX 6650 XT, driver 32.0.21045.35002, Ryzen 5 5600. Series S, 1920x1080, FSR Quality, XeSS FG 2, VSync 1. Dados e cache isolados em work/sanjake. Logs em logs/benchmark/auditretry-20261221-020333 (game.log, report.json, memory.csv, launch.log). auditwarm e auditoutside descartados por TIMEOUT.

Comando equivalente após apontar LOCALAPPDATA para a pasta work da sessão, com tag inédita

    ./scripts/run-benchmark.ps1 -Mode replay -Route 1 -Tag auditretry-20261221-020333 -MaxSeconds 3600

SHA-256 de bin/sanjake.exe e target/release/sanjake.exe após o teste 1F96C741745BBC693EF06696BA3C9E7437C81AD34B17682B6EBF249CC46725C7. Antes da compilação 108AE0EEDA2EBAC907372DCC98164BD8557F86C8E2E025F022B23670D7212F5B. Backup em logs/audit-20261221-014037.

| Fonte | Frames | s | FPS | 1% | 0,1% | P50/P95/P99 ms | >33,33 / >50 / >100 ms |
|---|---:|---:|---:|---:|---:|---|---|
| engine RUN_OK |1845|64,7|28,5|3,0|1,3|29,53 / 49,49 / 118,15|528 / 82 / 21|

Câmera aplicada em 1820/1820 frames de jogo. Pico de 1016,67 ms aos 58,43 s conforme game.log. O JSON estima 1000 ms pelo FPS mínimo arredondado. O launcher registrou exit -1 ao final. Causa não verificada.

Às 05:08:24 UTC o XeSS registrou 22,5 apresentações do jogo/s e 45 imagens/s, diferença de 22,5/s. Média apresentada, geração e latência ponta a ponta da rota inteira — Não verificado.

De 05:07:44 a 05:08:26 UTC, cinco amostras DXGI locais passaram de 6493 a 6418 MB sob orçamento de 6852 MB. Uso compartilhado de 1509 a 1421 MB. Às 05:08:27, 33 esperas de pipelines em 5,3 s, máximo individual 168,8 ms. Soma entre threads de 2326,8 ms não representa tempo de parede. Causa dos picos e degradação prolongada — Não verificado.

Instrumentação em crates/sanjake-hle/src/modules/gameinput/bench.rs (result e log_result) e scripts/benchmark-report.ps1 para P95 e limites estritos. Teste the_lows_are_of_the_longest_frames aprovado, fixtures JSON e CSV conferidas. cargo build --release --offline --locked -p sanjake concluído. Sem ganho atribuído.

Próximas medições com cache aquecido e mesma câmera, isolando FG, correlacionando esperas com frames e repetindo regiões por 30–60 minutos. RMV, PIX, RGP, RRA, ReBAR e equivalência visual — Não verificado.
