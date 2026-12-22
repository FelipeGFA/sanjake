# Orçamento DXGI da RX 6650 XT em 21/12/2026

## Resultado

O orçamento local do processo caiu na transição para renderização pesada em duas execuções. O evento veio de QueryVideoMemoryInfo. A troca de foco e o crescimento da memória de outro aplicativo não foram necessários para reproduzi-lo. A política interna do gerenciador de memória do Windows que decidiu o valor exato permanece não verificada.

| Rota 1 | Foco no evento | Antes → depois, MiB | Uso DXGI no evento | Uso não local | Resultado |
|---|---|---|---:|---:|---|
| A, 08:07:13.723 UTC | ChatGPT, PID 8808 | 7378 → 6358 | 4936 | 918 | RUN_OK |
| B, 08:10:29.822 UTC | SANJAKE, PID 23664 | 7378 → 6447 | 5048 | 932 | RUN_OK |

Na A, o processo do jogo era 11148. Após receber foco, quatro amostras ficaram entre 6424 e 6425 MiB. Na B, das 08:10:35 às 08:11:38, sete amostras em primeiro plano ficaram em 6479 MiB. O cache seguiu aquecendo. Não atribuir a diferença entre as execuções ao foco.

Na B, os contadores do Windows imediatamente antes e depois do evento foram os seguintes, em MiB. PerfCounters e DXGI têm cadências diferentes. Os valores arredondados não são medidas simultâneas.

| UTC | Local adaptador | Local jogo | Diferença | Comprometida adaptador | Comprometida jogo |
|---|---:|---:|---:|---:|---:|
| 08:10:29.499 | 5429 | 4639 | 790 | 6958 | 5443 |
| 08:10:30.010 | 6079 | 5289 | 790 | 7820 | 6304 |

O crescimento local de 650 MiB coincide com o do processo. A diferença é um indicador, sem identificação de propriedade exclusiva. Memória comprometida inclui recursos que não estão na VRAM local. Não somar LocalUsage de todos os processos. Na B os valores locais de dwm e AMDRSServ foram 540 e 86 MiB nas amostras correlacionadas às 08:10:24 e 08:10:29. Não há evidência de salto externo de 1 GiB nessa janela.

Entre 08:10:24 e 08:10:35 o total na placa contabilizado pela camada passou de 3387 para 5648 MiB. Objetos de textura passaram de 187 para 858, cópias de 94 para 526, texturas em streaming de 886 para 1246, RT de 0 para 275 e geometria de 513 para 641. São categorias da camada. O total DXGI abrange outros recursos. Não atribuir a decisão do Windows a uma categoria individual.

## Histórico

dxgi-eventos.csv inclui os nove eventos com campos completos encontrados em logs/benchmark/*/game.log e na cópia do play.log. O registro em host.rs só dispara para mudanças de pelo menos 256 MiB entre consultas. Os nove vieram de 7378, com uso local de 4936 a 5360 MiB, reserva zero e disponibilidade para reserva de 3817 MiB. Não é prova de limiar fixo. A disponibilidade para reserva não é memória adicional.

No play.log às 07:50:07, 6667 MiB usados contra 6318, com 7396 draws/frame às 07:50:06. Às 07:53:29, 6545 contra 6012, com 104 draws/frame às 07:53:28. De 07:52:48 a 07:53:59, uso local e não local reportados constantes em 6545 e 1737 MiB, orçamento oscilando de 6012 a 6401. As leituras históricas não incluem foco ou contadores externos. Não verificado se houve paginação ou se isso causou o atraso dos mips.

## Código e reprodução

crates/sanjake-gpu/src/host.rs, Host::video_memory e video_memory_groups consultam os segmentos local e não local. hostmem.rs usa os valores brutos. Em cardmem.rs, effective_budget respeita o sistema com card_budget default, stable_budget aplica cortes imediatamente e suaviza recuperações, e Figures::target desconta a margem maior entre 160 MiB e 1/32 do orçamento. Nenhuma dessas operações aumenta o valor reportado pelo Windows. O limite de categorias no pager tem outra finalidade.

Executável SHA-256 1DA8C52F749C09D9C9D8B31FD35DF622049247F07977F8524694FAAB6AD8455F. Full/Ultra, 1080p FSR Quality, FG desligado, pipeline_hold drawn, stream_pressure 0, orçamentos automáticos. Dados e cache de ensaio em uma pasta isolada. Sem mudanças nos limites do Windows ou no jogo instalado.

Pastas de coleta A e B em logs/dxgi-20261221-050618 e logs/dxgi-20261221-050906. Logs de jogo nas subpastas homônimas de logs/benchmark. Com LOCALAPPDATA do processo de ensaio apontando para work, foi executado em cada caso, substituindo a etiqueta por uma inédita para novas coletas

    ./scripts/run-benchmark.ps1 -Mode replay -Route 1 -Tag <etiqueta> -MaxSeconds 480

Cada probe.ps1 foi iniciado quatro segundos antes do harness em processo separado com a pasta de coleta como argumento. Encerra ao encontrar o arquivo done. A registra Local Usage, Non Local Usage e Dedicated Usage por processo. B inclui Total Committed. Os scripts join.py correlacionam as amostras mais próximas em UTC usando o identificador do adaptador e PIDs desta sessão. Para reproduzir o pós-processamento desta máquina

    python logs/dxgi-20261221-050618/join.py logs/dxgi-20261221-050618
    python logs/dxgi-20261221-050906/join.py logs/dxgi-20261221-050906
    python logs/dxgi-20261221-050618/history.py

Em dxgi-a.csv e dxgi-b.csv, budget, dxgi_used e shared são do processo via DXGI. focus é PID. global e game são Local Usage, remainder é a diferença. global_commit e game_commit só constam em B. Valores de memória em MiB.

Referências da Microsoft — [Residência](https://learn.microsoft.com/en-us/windows/win32/direct3d12/residency), [Orçamento](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/ns-dxgi1_4-dxgi_query_video_memory_info), [Reserva](https://learn.microsoft.com/en-us/windows/win32/api/dxgi1_4/nf-dxgi1_4-idxgiadapter3-setvideomemoryreservation).

Não elevar card_budget nem forçar reserva para simular VRAM livre. Próxima investigação recomendada com eventos VidMm de paginação e residência durante os picos, seguidos por teste isolado de devolução de heaps ociosos. Não foram medidos bytes recuperáveis com segurança.
