# Otimização `larp-amd` — RX 6650 XT (8 GB VRAM, ReBAR OFF) + Ryzen 5 5600 (6C/12T) + 16 GB RAM

**Data:** 2026-12-07  
**Build alvo:** `larp-amd` (`v2026.12.06-amd-4.5.1`) rodando `game_scarlett_master.exe` (`Xbox Series S`, `1280×720`, `FSR 4.1.2 Performance`, `FSR 3.1.6 FG 2×`, Hardware DXR 1.1 RT completo)  
**Hardware medido:** AMD Radeon RX 6650 XT (`1002:73ef`, RDNA2, 8 GB GDDR6, driver `32.0.21045.29003`, **ReBAR OFF / Above 4G OFF**), AMD Ryzen 5 5600 (6C/12T), 16 GB RAM.

---

## 1. Resumo Executivo (Baseline → Produção Final)

| Rodada / Onda | Descrição | FPS Real (`LAST_10` avg / p50 / max) | FSR FG 2× (steady-state) | `graphics queue` | `between lists` | `ExecuteCommandLists` | `Present max` | Erros reais | Auditoria Visual (`flash`) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **`w0-clean`** | Baseline original (`options.ini` padrão + `CARD_TIMES=1`) | `21.99 / 22.30 / 23.40` | `41.9–47.3` | `39.54 ms` | `7.38 ms` | `15.31 ms` | `53.75 ms` | `0` | Referência |
| **`w0b-tuning`** | Passo 1 (zero-compile): `game_taa=auto`, `gpu_debug=off`, `stream_budget=2500`, `workers=6`, `kept_mips_mb=512` (`CARD_TIMES=1`) | `25.07 / 26.60 / 28.00` | `51.6–52.4` | `30.09 ms` | `~6.8 ms` | `5.91 ms` | `55.12 ms` | `0` | **`9.7/10 PASS`** |
| **`w1-swap-rt`** | Passo 2 Wave 1: SwapChain `LARP_SWAP_SIZE=own` (`1280×720`, `tearing=true`), RT transient UAV pool, targeted UAV barriers (`CARD_TIMES=1`) | `25.41 / 25.70 / 30.10` | `51.9–60.2` | `28.27 ms` | `~6.5 ms` | `5.22 ms` | **`8.89 ms`** | `0` | **`9.5/10 PASS`** |
| **`w2-coalesce-batch`** *(rejeitado 2B)* | Wave 2A (`heapfeed` coalescing) + Wave 2B (`LARP_BATCH_PRE_LISTS=1`) (`CARD_TIMES=1`) | `24.13 / 24.90 / 25.70` *(regressão)* | `~48–51` | `29.00 ms` | `~10+ ms` (`no wait=7.05 ms`) | `7.04 ms` | `63.62 ms` | `0` | N/A (revertido para opt-in OFF) |
| **`w2b-heapfeed-only`** | Isolamento Wave 2A (`heapfeed` coalescing, `LARP_BATCH_PRE_LISTS=0`) (`CARD_TIMES=1`) | `27.64 / 26.95 / 32.60` | `54.3–64.1` | `26.10–28.49 ms` | `6.41–8.58 ms` | `5.93–6.44 ms` | `8.89–17.68 ms` | `0` | **`9.5/10 PASS`** |
| **`w3-cpu-r2`** | Passo 2 Wave 3: `LARP_BATCH_PRE_LISTS` default OFF, `Shadow::buffer_gpu()`, `DynamicSlots` bitset `u64` + `dynamic_kept` O(1) release, `pipeline_bg_threads=1` (`CARD_TIMES=1`) | **`28.89 / 29.30 / 34.00`** | `56.6–58.5` | `29.74–29.87 ms` (`gpu3d=86.2%`) | **`4.29 ms`** | **`5.81 ms`** | **`8.98 ms`** | `0` | **`9.5/10 PASS`** |
| **`w-final-prod`** | **Produção limpa** (`options.ini` final, **sem `LARP_CARD_TIMES`**) | **`31.24 / 32.05 / 34.90`** | **`60.3–64.7` (pico `69.6`)** | *(sem instrumentação)* | *(sem instrumentação)* | *(sem instrumentação)* | Mediana `30.6–31.3 ms` | **`0`** | **`9.5/10 PASS`** |

**Ganho total medido (`w0-clean` → `w-final-prod`):**
- **FPS real (média `LAST_10`):** `21.99` → **`31.24 FPS`** (**`+9.25 FPS` / `+42.1%`**)
- **FPS real (mediana `p50`):** `22.30` → **`32.05 FPS`** (**`+9.75 FPS` / `+43.7%`**)
- **FPS com FSR 3.1.6 FG 2×:** `41.9–47.3` → **`60.3–64.7 FPS`** contínuos (`15.7–16.2 ms` mediana, `0` late)
- **Utilização GPU 3D (`HW_UTIL`):** subiu para **`85.3–86.2%`** (antes gargalado em CPU/bolhas entre listas)
- **Qualidade visual:** **`9.5/10 PASS`** com RT DXR 1.1 completo, iluminação/GI, geometria e HUD intactos.

---

## 2. O Que Foi Alterado

### Passo 1 — Tuning Zero-Compile (`options.ini` + `bin/launch.ps1`)
- `game_taa = auto`: desliga o TAA redundante do jogo quando o FSR 4.1.2 já está ativo (redução imediata de `-9.45 ms` na graphics queue sem flicker/serrilhado).
- `gpu_debug = off`: desliga DRED overhead em produção (`ExecuteCommandLists` caiu `2.6×`).
- `stream_budget = 2500` + `kept_mips_mb = 512`: mantém a RX 6650 XT (8 GB VRAM, ReBAR OFF) confortável sem thrashing nem blur de texturas.
- `subrender_workers = 6`: elimina contenção SMT no Ryzen 5 5600 (6C/12T) em vez de 8 workers.
- `pipeline_bg_threads = 1`: reduz disputa de CPU durante compilação em background após `pipeline_hold = drawn` (derrubou `cpu_avg` de `81.5%` para `76.4%`).
- `bin/launch.ps1` estendido de forma retrocompatível para suportar `subrender_workers`, `kept_mips_mb` e `pipeline_bg_threads` diretamente via `options.ini` (basta rodar `series-s.cmd`).

### Passo 2 — Otimizações de Código Rust (`crates/larp-gpu`)
1. **Wave 1 — SwapChain + UAVs + RT Transient Pool:**
   - `crates/larp-gpu/src/host.rs`: adicionado `LARP_SWAP_SIZE=own|fit|full` (padrão `own` = `1280×720` clamped ao monitor), ativando `whole=true` (`CopyResource` direto em vez de upscale PS 4K), reduzindo back buffers em 9× e habilitando `ALLOW_TEARING` + Direct Flip (`the present` max caiu de `55.12 ms` → `8.89 ms`). Substituídas barreiras globais `UAV(NULL)` por `uav_barrier_for` / `uav_barriers_for` deduplicadas.
   - `crates/larp-gpu/src/rt.rs`: unificação de `decoded` + `instances` em um único pool transiente UAV (`TRANSIENT_UAV`, cap 64, alinhado a 256B, guard RAII `ReturnTransient`, gated por `FINISHED`), eliminando criações por frame, e substituição de barreiras `UAV(NULL)` por barreiras direcionadas.
2. **Wave 2A — Coalescing de `heapfeed.rs` (MANTIDO) vs Wave 2B (`LARP_BATCH_PRE_LISTS`, REVERTIDO PARA OPT-IN OFF):**
   - `crates/larp-gpu/src/heapfeed.rs`: enfileiramento CPU-side + coalescing consciente de gaps em `take_for_send()` (`LARP_HEAPFEED_GAP=4096` padrão, limite de chunk `4 MiB`, busca binária respeitando `cards_own`, ordem cronológica `seq`, +3 testes unitários). Reduziu cópias de **`2.187–2.314` → `104–135` cópias/frame (`18–22×`)** e derrubou esperas na copy queue.
   - `crates/larp-gpu/src/host.rs`: `LARP_BATCH_PRE_LISTS` foi validado via A/B como regressivo (`no wait` subiu de `1.6 ms` → `7.05 ms` por atrasar pré-listas) e foi fixado como **opt-in OFF por padrão**.
3. **Wave 3 — Cortes de CPU no Hot Path:**
   - `crates/larp-gpu/src/shadow.rs` + `crates/larp-gpu/src/draw.rs` + `crates/larp-gpu/src/host.rs`: adicionado `Shadow::buffer_gpu()`, eliminando **~20.000+ chamadas COM `GetGPUVirtualAddress()`/frame** nos hot paths de `root_srv`, `root_uav`, `view_bias` e `card_before`.
   - `crates/larp-gpu/src/descriptor/host.rs`: substituído `Vec<bool>` por alocador bitset `u64` (`DynamicSlots`, 64 slots por palavra com `trailing_zeros()` e salto de palavras cheias/vazias) + contador atômico `dynamic_kept` dentro do lock do slot para fast-path O(1) em `HostHeap::release` (+ teste unitário `dynamic_slots_bitset_alloc_and_release`).
   - `crates/larp-gpu/src/host.rs`: `FastSet` em `object_send` e `Option<FastSet<usize>>` lazy em `Host::submit`.

---

## 3. Automação & Reprodutibilidade

- **Harness automatizado:** `scripts/run-rx6650xt-auto.ps1`
  - Lê `stdout` + `stderr` em paralelo, aguarda **12 s** após `the title gets its input` antes de enviar `Enter` (via Win32 `SetForegroundWindow` + `keybd_event`) a cada 5 s até detectar entrada no mundo (`draws/frame >= 1500`), sustenta 125 s, captura apenas 2 PNGs sob demanda nos últimos 4 s (sem contaminar FPS), registra `HW_UTIL` e encerra via `WM_CLOSE`.
- **Perfis interativos:** `profile-rx6650xt.ps1` / `profile-rx6650xt.cmd` (ou diretamente `series-s.cmd`, que já lê o `options.ini` otimizado).
- **Testes unitários:** `cargo test -p larp-gpu --lib` — **74/74 PASS**.
- **Logs e capturas de prova:**
  - `logs/auto-w0-clean.log`, `logs/auto-w0b-tuning.log`, `logs/auto-w1-swap-rt.log`, `logs/auto-w2-coalesce-batch.log`, `logs/auto-w2b-heapfeed-only.log`, `logs/auto-w3-cpu-r2.log`, `logs/auto-w-final-prod.log`
  - `captures/w0-clean`, `captures/w0b-tuning`, `captures/w1-swap-rt`, `captures/w2b-heapfeed-only`, `captures/w3-cpu-r2`, `captures/w-final-prod`

> **Nota de estabilidade observada (RX 6000 / RDNA2):** em uma das rodadas (`w3-cpu`), ocorreu um TDR pontual na transição de entrada do mundo (`0x887A0006` / `DXGI_ERROR_DEVICE_HUNG`, já documentado em `options.ini` para placas RX 6000). A repetição (`w3-cpu-r2`) e a validação final de produção (`w-final-prod`) completaram >125 s contínuos com `0` erros reais e `9.5/10 PASS`. Caso volte a ocorrer TDR em alguma cena específica, reativar `gpu_debug = on` em `options.ini` permite coletar o hash do shader em `logs\play.log`.

---

## 4. Otimização em 1080p (`1920×1080`) — Gargalos & Resultados

### 4.1 Diagnóstico de Gargalo em 1080p (RX 6650 XT vs Ryzen 5 5600)
Com todas as otimizações de engine (Waves 1, 2A e 3 + `options.ini` de produção), **`1920×1080` é 91–96% GPU-3D bound** na RX 6650 XT:
- **CPU não é gargalo:** a CPU entrega submissões **`26–34 ms` adiantada** em relação à GPU (`0.000 ms` de submissões atrasadas, `cpu_avg = 71.8–74.6%`).
- **Principais consumidores de GPU em 1080p (`LARP_CARD_TIMES`):**
  1. **Shaders compute pesados:** `7a071f906f98311b` (`2.18 ms`), `f8425d3c03df62a0` (`1.33 ms`), `919bafe017d59512` (`1.16 ms` → caiu para `0.38 ms` após tuning), `39f0e9aeb156a61c` (`0.92 ms` → `0.48 ms`), `36f04a4ed0ad1d9b` RT (`0.68 ms` → `0.20 ms`), `5cf00dc39042edaf` (`0.68 ms` → `0.54 ms`), `0a5ecfee6b79e13b` (`0.63 ms`).
  2. **Passes pixel em 1080p nativo (não escalam com resolução interna):** `pixel 456f02b52910aabc` (`1.74–1.78 ms`), `pixel 48e74d16cbfa45e3` (`0.60 ms`), `pixel 6318f669e4f17d65` (`0.52 ms` → substituído/reduzido com `motion_blur=off`), `pixel 21e71a8255a23fba` (`0.38 ms` → `0.20 ms`).
  3. **Overhead de camada + FSR:** `between lists` (`3.48–3.72 ms`, sendo `~2.1–2.5 ms` ocupados pelos passes internos de `FSR 4.1.2` + `FSR 3.1.6 FG` fora de `cardzones`, + `0.49–0.68 ms` atrás da copy queue, + `0.29 ms` de readback de timestamps que desaparece com `CARD_TIMES=0`), `ray-tracing structure builds` (`1.37–1.49 ms`), `uploads into texture objects` (`0.89–1.23 ms`).
- **Async Compute (`subrender_workers = 5`) testado e rejeitado (`w1080-perf50-async`):** moveu RT builds (`1.34 ms`) para compute queue, porém dobrou `ExecuteCommandLists` (`8.0` → `18.0`/frame) e explodiu `between lists` (`3.78` → `9.80 ms`), piorando frame pacing. Mantido `subrender_workers = 6` (`async compute off`).
- **Descoberta importante nos defaults do Series S (`first settings apply`):** `directional_screen_space_shadow_quality` e `world_height_shadow_quality` já são **`0` (OFF)** no Series S; setá-los para `1` em `w1080-tuned2` elevou `compute 7a071f906f98311b` (`2.18 → 3.58 ms`) e `pixel 48e74d16cbfa45e3` (`0.60 → 0.96 ms`). Reverter ambos para `default` (`0`) recuperou esse custo no benchmark final.

### 4.2 Tabela Comparativa de Rodadas em 1080p

| Rodada | Configuração (`1920×1080`) | FPS Real (`LAST_10` / steady pesado) | FPS Real (cenas médias / pico) | FSR FG 2× (steady-state) | `graphics queue` | `HW_UTIL` (`cpu` / `gpu3d`) | Erros | Auditoria Visual (`flash`) |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **`w1080-base`** | `settings.ini` original (`upscaler_mode=balanced` `1120×624`, `texture_detail=full`, `CARD_TIMES=1`) | `24.14 avg / 23.75 p50` | `27.1` / `28.1` | `46.1–53.2` | `36.80–39.03 ms` | `81.5% / 95.4%` | `0` | Referência |
| **`w1080-perf50`** | `FSR Performance` (`960×544`), `texture_detail=1 level down`, `workers=6` (`CARD_TIMES=1`) | `24.6–25.2` (4.4k–4.7k draws) | `~27` / `31.7` | `49.2–58.1` | `36.29–37.49 ms` | `74.6% / 91.1%` | `0` | — |
| **`w1080-perf50-async`** *(rejeitado)* | Igual + `workers=5` (Async Compute ON, `CARD_TIMES=1`) | `24.0–25.1` *(pior pacing)* | — | `48.2–51.5` | `36.5+ ms` (`between=9.80 ms`) | — | `0` | Rejeitado |
| **`w1080-tuned`** | + VRS ON, volumetrics/water/SSS/POM/soft shadows=low, particle shadows=off, SSRO=1, water refl `256×128` (`CARD_TIMES=1`) | `26.21 avg` (`25.8–27.6`) | `27.6–31.1` / `31.3` | `50.7–54.7` (pico `57.8`) | `35.44–35.68 ms` | `72.6% / 90.7%` | `0` | **`9.1/10 PASS`** |
| **`w1080-tuned2`** | + `motion_blur=off`, directional shadow/GI/lighting/mirror/particles/decals/alpha trans/fur/water=low, `rt_dynamic_shadows=off`, `lod_scale=0.75` (`CARD_TIMES=1`) | `26.3–28.5` (4.4k–5.9k / 3.4k draws) | `28.5–28.8` / `32.2` | `50.2–53.6` (pico `58.5`) | `32.44–32.53 ms` | `72.6% / 86.4%` | `0` | **`9.3/10 PASS`** |
| **`w1080-final-prod`** | **Produção limpa 1080p** (mesmo perfil + `directional_screen_space_shadow_quality=default(0)` e `world_height_shadow_quality=default(0)`, **sem `CARD_TIMES`**) | **`27.57 avg / 27.55 p50`** (4.7k–5.9k draws) | **`29.0–32.9` / `34.1`** | **`53.5–57.4` (cenas médias `60.1–68.2`)** | *(sem instrumentação)* | **`71.8% / 96.4%`** | **`0`** | **`9.3/10 PASS`** |

### 4.3 Ganho Total em 1080p (`w1080-base` → `w1080-final-prod`)
- **FPS real (média `LAST_10`, cenas pesadas de 4.7k–5.9k draws):** `24.14` → **`27.57 FPS`** (**`+3.43 FPS` / `+14.2%`**)
- **FPS real (mediana `p50`):** `23.75` → **`27.55 FPS`** (**`+3.80 FPS` / `+16.0%`**)
- **FPS real em cenas normais/pico no mundo:** **`29.0–34.1 FPS`** (**`60.1–68.2 FPS`** com FSR 3.1.6 FG 2×)
- **Frame pacing FG 2× em cenas pesadas:** **`52.9–57.4 FPS`**, mediana **`18.7–19.2 ms`**, **`0 over 25 ms`**, **`0 under 8 ms`**, **`0 late`**
- **Eficiência GPU-3D (`HW_UTIL`):** **`96.4%`** (`cpu_avg = 71.8%`), `0` erros reais em `193 s` (`REASON=WORLD_OK`).
- **Backup original do usuário preservado:** `C:\Users\PC\AppData\Local\larp\data\7952987A\settings.ini.bak-1080p-orig`.
- **Logs e capturas 1080p:** `logs/auto-w1080-base.log`, `logs/auto-w1080-perf50.log`, `logs/auto-w1080-perf50-async.log`, `logs/auto-w1080-tuned.log`, `logs/auto-w1080-tuned2.log`, `logs/auto-w1080-final-prod.log` e `captures/w1080-*`.

## 5. Wave 4 — 1080p Sem FrameGen (~30 FPS reais), Anti-Flicker e Correção de VRAM no F10

### 5.1 Otimizações de Código Implementadas (Wave 4)
1. **Fix do bug de queda permanente de FPS ao trocar opções no F10 (`crates/larp-gpu/src/dlss.rs`, `crates/larp-gpu/src/mips.rs`):**
   - **Causa raiz:** em GPUs de 8 GB VRAM (RX 6650 XT), um `frame reset` via F10 fazia os render targets antigos + novos + 2 contextos FSR coexistirem na VRAM, forçando o WDDM a paginar os novos render targets para RAM via PCIe (~9 FPS permanentes).
   - **Solução:** em `dlss::resetting()`, drenamos o trabalho em voo da GPU com `host::settle_now(WHY_SYNC)`, destruímos o contexto de FrameGen com `dlssfg::before_resize()`, e liberamos o cache de mips com `mips::drop_all_kept()` antes de o jogo realocar os render targets.
2. **Cópias diretas na Graphics Queue (`LARP_DIRECT_COPIES_KB`, `crates/larp-gpu/src/host.rs`):**
   - Uploads pequenos (`<= 512 KiB` por padrão; `0` desativa) de `fed_heap`, `taken` e buffer objects (mantendo `pieces` sparse/tiled na `copy_queue` com `copies_behind_tiles()`) agora vão direto para a `GRAPHICS` queue via `Host::copy_send_direct()` em seu próprio `ExecuteCommandLists`, garantindo implicit decay `COPY_DEST -> COMMON` + flush de cache antes dos command lists do jogo e eliminando bolhas cross-engine `CopyQueue -> GraphicsQueue` (`between lists` caiu de `2.11–2.83 ms` para `1.564 ms`, `behind a wait for the copy queue` caiu pela metade de `0.60–1.10 ms` para `0.320 ms`).

### 5.2 Diagnóstico de Flickering e Decisões Rejeitadas
- **Desligar FrameGen (`frame_generation = off`):** economizou **`-2.15 ms/frame`** de GPU (`between lists: no wait put on the queue` caiu de `2.47 ms` para `0.26–0.36 ms`), elevando diretamente o FPS real em 1080p.
- **Anti-Flicker em superfícies, reflexos e sol:** restaurar **`ssro_sample_count = default (2)`** e **`vrs_enabled = default (off)`** mantendo **`FSR 4.1.2 Performance`** eliminou o granulado/stippling em superfícies reflexivas/metálicas e halos em bordas finas (validado por auditoria visual `flash`: **`9.3 / 10 PASS`**).
- **`FSR 3.1.6` (`LARP_FSR_VERSION=3`) rejeitado:** deu `+1.08 ms` (`pixel 456f02b5` `1.73 → 0.64 ms`), mas reprovou na auditoria visual (**`7.8 / 10 FAIL`**) por shimmering em grades finas e falta de ML-denoising no input `960×544`. **Mantido `FSR 4.1.2`.**
- **`global_illumination_quality = default (medium)` rejeitado (`w1080-w4-direct`):** custou **`+4.7 ms/frame`** (`-4 FPS`, `RaytraceVBuffer 6d7fe774` `0.25 → 3.24 ms`, BVH builds `1.40 → 2.57 ms`). **Mantido `low`.**
- **Desligar RT:** não recomendado (custo total do RT em 1080p tuned é apenas `~2.5–3.3 ms/frame`, e a iluminação do GTA VI depende de RTGI).

### 5.3 Resultados Finais 1080p Sem FrameGen (`CARD_TIMES=0`, FSR 4.1.2 Performance, Anti-Flicker ON)

| Rodada | `LARP_DIRECT_COPIES_KB` | Cenas Leves (`~2k` draws) | Cenas Médias (`2.6k–4.1k` draws) | Cenas Pesadas (`4.6k–6.3k` draws) | Média Gameplay | `HW_UTIL` (`cpu` / `gpu3d` / `copy`) | Erros | Auditoria Visual (`flash`) |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: | :---: | :---: |
| **`w1080-nofg-final`** | `512` (padrão) | — | **`30.3–31.8 FPS`** | **`28.3–30.2 FPS`** (`29.3` a 6.3k draws) | **`29.73 FPS`** *(últ. 10)* | `69.6% / 91.3% / 20.7%` | **`0`** | **`9.3 / 10 PASS`** |
| **`w1080-nofg-direct2m`** | `2048` | **`38.7–39.6 FPS`** | **`30.1–32.7 FPS`** (`30.5` a 4.1k draws) | **`29.0–29.7 FPS`** (`29.7` a 5.6k draws) | **`30.69 FPS`** *(18 janelas)* | `71.1% / 89.3% / 19.9%` | **`0`** | *(mesmo perfil)* |

- **Estabilidade comprovada:** 2 execuções consecutivas de produção sem crash, `REASON=WORLD_OK` (`127.7s` e `127.5s` no mundo), `0` erros reais e frame pacing `change median 1.0–1.8 ms`.
- **Logs e capturas Wave 4:** `logs/auto-w1080-nofg-fsr4.log`, `logs/auto-w1080-nofg-fsr3.log`, `logs/auto-w1080-w4-direct.log`, `logs/auto-w1080-nofg-final.log`, `logs/auto-w1080-nofg-direct2m.log` e `captures/w1080-nofg-final/`.

---

## 6. Wave 5: Anti-Flicker GI=Default & Otimizações Multi-Crate (1080p Sem FrameGen)

### 6.1 Resolução Definitiva do Micro-Flickering (`global_illumination_quality = default`)
- O usuário enviou captura de GIF mostrando micro-flickering ("fervura" da luz amarela/solar na parede da cela atrás da pia) mesmo com `ssro_sample_count=default` e `vrs_enabled=default`.
- O teste `w1080-nofg-gi-med` confirmou que restaurar **`global_illumination_quality = default` (medium)** elimina o micro-flickering na parede/superfícies (`27.0–28.2 FPS`, `36.4–37.1 ms/frame`, `gpu3d_avg = 88.2%`, `0` erros).
- A partir da Wave 5, **`global_illumination_quality = default`** foi mantido como padrão obrigatório.

### 6.2 Otimizações Aplicadas na Wave 5 (`larp-gpu`, `larp-hle`, `apps/larp`)
1. **Cache do Perf Overlay em VRAM (`crates/larp-gpu/src/overlay.rs`):**
   - Textura do overlay cacheada em `DEFAULT` heap na VRAM (atualizando apenas quando o texto/layout muda), cortando `layer: the present's copy` pela metade (`0.593–0.772 ms` -> **`0.304–0.313 ms`**).
2. **Deduplicação de Uploads de Textura por Hash (`crates/larp-gpu/src/texevents.rs`, `crates/larp-gpu/src/resource.rs`, `crates/larp-gpu/src/host.rs`):**
   - Texturas read-only (`flags & 0x7 == 0`) já alimentadas (`fed()`) têm seus runs verificados via prefixo `blake3` de 128 bits (`HostTexture::same_upload` / `set_upload`), evitando `detile_into`, buffer `UPLOAD` PCIe e `CopyTextureRegion` redundantes quando os bytes não mudaram, além de deduplicar subrecursos sobrescritos em `Host::object_send`.
   - Cortou `layer: uploads into texture objects` pela metade (`1.01–1.05 ms` -> **`0.516–0.526 ms`** em `w1080-w5d4-diag`).
3. **Host & Barreiras (`crates/larp-gpu/src/host.rs`, `crates/larp-gpu/src/barriers.rs`, `crates/larp-gpu/src/resource.rs`):**
   - Cache de `Twin::footprints`, hoisting de estado em `record_plane_pass`, skip de `twin_in` em `DISCARD`/`NO_ACCESS`, remoção de `GRAPHICS.Signal` redundante antes de `send_groups`, e troca de `UAV(NULL)` por barreiras direcionadas em `prelude`/`card_constants_at`.
4. **Ray Tracing / BVH (`crates/larp-gpu/src/rt.rs`):**
   - Compartilhamento zero-copy (`Arc<Range>`) em `copied()` para BLAS estáticos (`!top && !updatable`), hoisting de `INSTANCES` para fora do loop, `D3DCOMPILE_OPTIMIZATION_LEVEL3` (`0x8000`), hoisting de `tf.Load4` no HLSL de `TRIANGLES`, `InterlockedAdd` morto restrito a `diagnostics`, e pool `SCRATCH_UAV` para `rehydrated`.
5. **HLE & Host App (`crates/larp-hle/src/modules/{apu,audio,dstorage,waits}.rs`, `apps/larp/src/heap_events.rs`):**
   - Reúso de buffers scratch TLS em `heap_events`, `apu` (Opus/PCM), `audio` (XMA) e `dstorage` (2 slots <= 8 MiB); workers de `dstorage` limitados a `(available_parallelism()/2).clamp(2, 6)` (`6` no Ryzen 5 5600); `Sleep(0)` spin-backoff mantido opt-in via `LARP_SLEEP0_SPIN=1` (`default = off` após A/B provar regressão de `preparing` com spin incondicional).

### 6.3 Testes A/B Rejeitados na Wave 5
- `LARP_SLEEP0_SPIN=1` incondicional: regrediu `preparing` (`3.1 -> 7.7 ms`) no 6C/12T; mantido opt-in.
- `UAV(NULL)` após `BuildRaytracingAccelerationStructure` (`w1080-w5c-rtuav`): regrediu `gpu3d_avg` para `76.5%` e `on the GPU` para `12.4–14.3 ms` (`19.4–26.5 FPS`); mantidas barreiras direcionadas `uav_barrier_of`.
- `LARP_ANTILAG2=0` (`w1080-w5b-noal2`): caiu para `~4 FPS` (`203 ms on the GPU`); mantido Anti-Lag 2 ativo.
- `copy_send_direct` com `!pieces.is_empty()` (`w1080-w5d3-prod`): causou `0x887A0005` (`DEVICE_HUNG`); mantido `pieces.is_empty()`.
- `Host::present` sem `CopyResource` em `whole=true` (`w1080-w5d-prod`) e skip de listas `untouched()` (`w1080-w5d2/w5e`): causaram tela preta por incompatibilidade SRV de `shown` e listas que gravam draws via descriptor heaps sem tocar `named`/`deferred`. Revertidos imediatamente.

### 6.4 Resultado Final Wave 5 (`w1080-w5-final-prod`, `CARD_TIMES=0`, 90.6s no mundo)
- **GPU 3D Utilization (`HW_UTIL`):** **`99.2%`** (`cpu_avg=66.4%`, `gpu_copy_avg=20.1%`, 11 amostras) — GPU totalmente saturada sem bolhas relevantes (vs `88.2%` em `w1080-nofg-gi-med`).
- **Frametime & FPS (`1080p FSR 4.1.2 Performance, GI=default, Sem FrameGen`):**
  - Cenas leves (`~1.1k` draws): **`32.0 FPS` (`31.3 ms/frame`)**
  - Cenas médias (`3.8k–5.2k` draws): **`28.0–28.9 FPS` (`34.6–35.9 ms/frame`)**, com `0.2–1.1 ms on the GPU`
  - Cenas muito pesadas (`6.5k` draws): **`27.3 FPS` (`36.7 ms/frame`)**
  - **Estabilidade:** **`REASON=WORLD_OK`**, `0` erros, `0` draws descartados; auditoria visual (`flash`) em `captures/w1080-w5-final-prod/`: **`9.5 / 10 PASS`**.
- **Testes unitários (`cargo test -p larp-gpu --lib`):** **`75 passed; 0 failed; 9 ignored`**.
- **Limitação remanescente:** `dxc.exe` não está instalado no ambiente para recompilar os 6 shaders de RT em `shaders/replace` (ex.: `6d7fe774` e `7a071f90` que consome `~2.68 ms/frame`), e os próprios shaders do jogo em `GI=default` somam `~33–35 ms` de execução pura na RX 6650 XT em cenas de 5k–6k draws.

---

## 7. Wave 7: Port dos PRs da Comunidade (`larp-amd`) & DXC `v1.8.2407`

### 7.1 PRs Portados e Validados (`12 PRs`)
- **VRAM / GPU / Streaming:**
  - **PR #590** (`hostmem.rs`, `residency.rs`, `lib.rs`): `SetResidencyPriority` para manter memória quente de frame residente em 8 GB VRAM.
  - **PR #519** (`pager.rs`, `cardmem.rs`, `hooks.rs`): proteção de categorias pequenas de streaming e empréstimo de budget em Menu/Map.
  - **PR #533** (`pieces.rs`): chunks menores para geometria sparse.
  - **PR #444**: liberação de texture views obsoletas após reset do renderer.
  - **PR #472** (`antilag.rs`): chamada de Anti-Lag 2 antes da amostragem de input.
- **CPU / Formatos / Shader Lowering:**
  - **PR #375** (`slotfree.rs`): cursor de prefixo para eliminar rescan $O(N^2)$ (upstream `#1576`).
  - **PR #374** (`watch.rs`): scan zero-alloc, binary search em runs e fast path VEH de bloco único (upstream `#1587`).
  - **PR #372** (`larp-formats/src/texture.rs`): otimização de tiling 3D e cache de `block_log2` (upstream `#1436`).
  - **PRs #438, #439, #440, #441** (`crates/larp-shader`): reutilização de análise de branch, constantes e declarações DXIL no lowering.
- **Shaders RT (`shaders/replace`) com `dxc.exe v1.8.2407`:**
  - Desativados os atomics globais `rt_counts.InterlockedAdd` (`u252`) fora de `LARP_DIAGNOSTICS` nos 6 shaders RT (`08e50a38`, `0fa0a1fc`, `381ef164`, `41d94341`, `6d7fe774`, `8e5d070d`).

### 7.2 PRs Rejeitados / Não Aplicados em A/B
- **PR #489** (`heap_first_lane` no Windows AMD): causou **`0x887A0005` (`REASON=GPU_FAILURE`)** aos `24.4s` em `w1080-w7-prs`; revertido imediatamente e validado estável em `w1080-w7b-no489`.
- **DXC `2026_11_26`:** causou `0x887A0005` no `amdxc64`; substituído por **`v1.8.2407` (`2024-07-31`)**.
- **PRs #571, #622, #442:** conflitos com patches locais já ativos (`dstorage.rs`, `overlay.rs`, `larp-shader`); mantidas as implementações locais equivalentes.

### 7.3 Resultado (`w1080-w7b-no489`, `92.7s` no mundo)
- **`preparing` (CPU):** caiu para **`2.4–2.7 ms/frame`** (vs `3.2–4.4 ms` na Wave 5).
- **Frametime & FPS:** **`28.8–39.7 FPS` (`25.2–34.7 ms/frame`)** com **`0.0–0.2 ms on the GPU`** na maior parte das janelas; `gpu3d_avg = 94.7%`, `cpu_avg = 66.3%`, `REASON=WORLD_OK`, `0` erros.
- **Testes unitários:** `larp-gpu` (**103 testes, 0 falhas**) + `larp-formats` (**39 passed, 0 failed**).

## 8. Wave 8 — Eliminação de Bolhas de `copy_queue` em Cenas Pesadas (`host.rs`)

### 8.1 Diagnóstico (`w1080-w7-diag`, `CardTimes=1`, 5.1k draws)
- Em cenas pesadas (`5,121 draws/frame`), `between lists` atingia `5.085 ms`, dominado por:
  - `behind a wait for the copy queue`: `2.322 ms` (`6.0` stretches/frame) — uploads de `heapfeed` + `up` acima de `512 KiB` ou concorrentes com `pieces` iam para `copy_queue` e travavam `GRAPHICS` via `Wait(&copy_fence)` na mesma submissão.
  - `after layer: copies back behind the lists`: `1.166 ms` (`6.0` stretches/frame) — bolha de espera imediatamente atrás de `copyback::behind`.

### 8.2 Alterações (`crates/larp-gpu/src/host.rs`)
- **Threshold padrão `LARP_DIRECT_COPIES_KB`:** elevado de `512 KiB` para **`4096 KiB` (`4 MiB`)**.
- **Desacoplamento `pieces` vs `up + heap` em `small_and_heap_send`:** uploads de `up` (`owned_sends`) e `heapfeed` agora vão direto para `copy_send_direct` na `GRAPHICS` mesmo quando `pieces` (geometria sparse) está ativo na `copy_queue`.
- **Batching de `copy_send_direct` em `pre_lists`:** `copy_send_direct` agora recebe `batch: Option<&mut Vec<Option<ID3D12CommandList>>>` e empilha sua command list em `pre_lists` em vez de emitir um `ExecuteCommandLists` isolado.

### 8.3 Validação A/B
- **Diag (`w1080-w8-diag` vs `w1080-w7-diag`, `CardTimes=1`, `135s`):**
  - Cenas pesadas (`5.1k–5.2k draws/frame`): **`50.4 ms -> 42.9 ms/frame`** (`19.8 -> 23.3 FPS`, **`-7.5 ms`**), `graphics queue` **`39.80 -> 31.64 ms`**.
  - `after layer: copies back behind the lists`: caiu de `1.166 ms` para `<0.2 ms` (fora do top 20).
  - `gpu3d_avg`: **`86.4% -> 91.1%`**, `cpu_avg`: **`82.2% -> 76.8%`**.
- **Produção (`w1080-w8-prod`, `-Tuning`, `90.2s` no mundo):**
  - **`REASON=WORLD_OK`**, `0` erros, `0` draws dropados.
  - **`gpu3d_avg = 97.4%`** (vs `94.7%` na Wave 7), **`cpu_avg = 51.2%`** (vs `66.3%` na Wave 7).
  - **`preparing = 2.0–2.8 ms`** em cenas leves (`35.4–38.5 FPS`), `27.2–32.0 FPS` em médias, `22.3–22.8 FPS` em streaming pesado (`4.1k–4.7k draws`).
- **Testes unitários:** `cargo test -p larp-gpu --lib` (**86 passed, 0 failed, 12 ignored**).

## 9. Wave 9–10 — Port Cirúrgico de `larpcity/larp` (`release/amd-v1.2.4`) + Modo `Detail` no F9 (`66c42d0`)

### 9.1 Avaliação de `release/amd-v1.2.4` vs Base Wave 8 (`backup/amd-1.2.4-wave9`)
- O rebase completo para `larpcity/release/amd-v1.2.4` trouxe `LARP_COHERENT_VIEWS=1` por padrão em AMD (`+9 ms` na RDNA2; desligá-lo causou flickering de texturas e iluminação ao abrir o HUD) e `1.08 GB` em Shared System Memory (`gpu_copy_avg = 52%`).
- Decisão baseada em A/B: manter a base limpa **`amd-4.6` + Waves 1–8** (zero flickering sem precisar de `LARP_COHERENT_VIEWS`) e **portar cirurgicamente** apenas os commits de ganho comprovado da `1.2.4`, sem alterar `larp-shader`.

### 9.2 Commits Portados Cirurgicamente (`66c42d0`)
- **`#1716` (`db76869`)** (`crates/larp-formats/src/texture.rs`): macro-tile cache-line coalesced detile/tile e static swizzle LUTs.
- **`#2337` (`7cc0059`)** (`crates/larp-gpu/src/draw.rs`): compactação in-place de ranges unidos.
- **`#1549` (`64aebe5`)** (`crates/larp-hle/src/modules/dstorage.rs`): fix de *head-of-line blocking* no staging do DirectStorage + cap de workers pela RAM instalada.
- **`#3219` / `#2378` (`64aebe5`)** (`crates/larp-gpu/src/host.rs`): `self.behind_copies(GRAPHICS)` antes de `sparse tile unmaps` em `tiles_send` (elimina race de `0x887A0006` / `DEVICE_HUNG`).
- **`#611` (`64aebe5`)** (`crates/larp-gpu/src/host.rs`): espera síncrona em fatias de 1s checando `GetDeviceRemovedReason()` em vez de `WaitForSingleObject(INFINITE)`.
- **Overlay F9 Modo `Detail` (`64aebe5`)** (`crates/larp-gpu/src/overlay/perf.rs`, `host.rs`): cicla `Off -> Normal -> Detail` (ou `LARP_PERF_OVERLAY=detail`), exibindo `DRAWS` (+ dropped), `CPU/GPU` (`prep` + `wait` ms), `QUEUE` (`in-flight` + `dir 4096K`) e `VRAM ROOM` (`MB free`).
- **Rejeitado em A/B:** **`#2100` (`mimalloc`)** — no toolchain Windows GNU aumentou `cpu_avg` de `36.4% -> 60.1%` e regrediu `1k–2k draws` (`21.38 -> 18.84 FPS`); revertido em `66c42d0`.

### 9.3 Validação A/B (Mesmo ambiente, FSR Balanced `1120×624 -> 1920×1080`, `taa=0`, `-Tuning`, 90s)
| Faixa | `w10-baseline` (`698655f`) | `w10-no-mimalloc` (`66c42d0`) | `w10-ab-nores` (`66c42d0`, `LARP_RESIDENCY_PRIORITY=0`) |
| :--- | :--- | :--- | :--- |
| **`1000–2000 draws`** | `21.38 FPS` (`47.41 ms`, `prep 3.27 ms`) | `22.2–23.5 FPS` estáveis (`42.6–45.1 ms`) | **`21.25 FPS` (`47.43 ms`, `prep 2.64 ms`, `-19%` CPU)** |
| **`2000–3500 draws`** | `13.00 FPS` (`85.52 ms`, `prep 11.76 ms`) | **`16.00 FPS` (`64.32 ms`, `+23.1%` FPS)** | **`16.25 FPS` (`61.95 ms`, `+25.0%` FPS, `-23.6 ms`!)** |
| **`cpu_avg` / `gpu3d_avg`** | `36.4%` / `96.0%` | `42.5%` / **`96.2%`** | **`36.4%`** / `93.8%` |
| **Estabilidade** | `REASON=WORLD_OK`, `0` erros | `REASON=WORLD_OK`, `0` erros | `REASON=WORLD_OK`, `0` erros |

- **Testes unitários:** `larp-gpu` (**100 testes, 0 falhas**) + `larp-formats` (**45 passed, 0 failed**).
- **Auditoria visual (`captures/w10-no-mimalloc`):** **`9.8/10 PASS`** (iluminação, reflexos, texturas e legendas limpas, zero flickering/artefatos).

## 10. Wave 11 — 15 Commits `perf` Cirúrgicos de `release/amd-v1.2.4` + `#1161` + Real-FFT DSP (`8659677`)

### 10.1 Diagnóstico (`w11-base-diag`, `CardTimes=1`, FSR Balanced)
- Em `cf580f3`, `layer: direct buffer copies` (`4096 KiB`) consumia **`3.77–4.19 ms`** da fila `GRAPHICS` (em `96%` busy), enquanto as 2 submissões na `copy_queue` geravam `behind a wait for the copy queue = 1.44–11.28 ms` por não sinalizarem `copy_fence` antecipadamente.

### 10.2 Otimizações Portadas (`cf580f3..8659677`, zero alterações em `larp-shader`)
- **GPU / RT / Indirect / Copy Overlap:**
  - **`#1161` (`caf3515`)**: `signal_copies()` imediato após `small_and_heap_send` para sobrepor `copy_queue` com `sparse`/`card_before`/`Touch`.
  - **`LARP_DIRECT_COPIES_KB=512` default**: devolve transferências `>512 KiB` para a `copy_queue` assíncrona junto com `#1161`.
  - **`#1477`**: argument clamp shader sem atomics globais por thread nem loop CAS.
  - **`#1278`**: hoist de loads invariantes da matriz 3×4 para fora do loop `TRIANGLES` de RT.
- **CPU / Lock-free Seqlocks / Zero-Alloc:**
  - **`#1566` (`finals`)**, **`#1526` (`regions`)**, **`#1537` (`bufobj`)**, **`#1765` (`object`)**: fast paths lock-free com seqlock e fix de leak `NAMED`.
  - **`#1926`** (aliases de mapped views em 1 passada), **`#1200`** (skip query mutex quando ocioso), **`#2158`/`#2159`/`#1683`/`#2151`/`#2152`** (reuso de capacidade em `allocators`, `query`, `pager`, `input`).
- **Revertido por regressão A/B (`w11-final-prod`):** `#1824` (1024-pt real-FFT DSP) + lazy `Touch` regrediram global (`19.86 -> 18.34 FPS`, `cpu_avg 33.4% -> 41.8%`) e foram revertidos para manter exatamente o vencedor `w11-dir512`.

### 10.3 Validação A/B (FSR Balanced `1120×624 -> 1920×1080`, `taa=0`, `-Tuning`, 90s)
| Faixa | Baseline (`w10-baseline`, `698655f`) | Vencedor Mantido (`w11-dir512`, `caf3515` + `dir=512`) |
| :--- | :--- | :--- |
| **Global (`AVG_FPS` / `AVG_MS`)** | `19.17 FPS` (`57.44 ms`) | **`19.86 FPS` (`52.41 ms`, `-5.03 ms`)** |
| **`1000–2000 draws`** | `21.38 FPS` (`47.41 ms`, pico `23.5`) | **`21.84 FPS` (`46.44 ms`, pico `24.6 / 40.7 ms`)** |
| **`2000–3500 draws`** | `13.00 FPS` (`85.52 ms`, `prep 11.76 ms`) | **`16.18 FPS` (`62.10 ms`, `+24.5%` / `-23.4 ms`)** |
| **`cpu_avg`** | `36.4%` | **`33.4%` (`-3.0%`)** |
| **Estabilidade** | `REASON=WORLD_OK`, `0` erros | `REASON=WORLD_OK`, `0` erros |

- **Testes unitários:** `larp-gpu` (**110 passed, 0 failed**), `larp-hle` (**81 passed, 0 failed**), `larp-formats` (**45 passed, 0 failed**).
- **Auditoria visual (`captures/w11-final-prod`):** **`9.7/10 PASS`** (sem flickering, iluminação/texturas/sombras e legendas limpas).

---

## 11. Wave 12 — Redução de Tráfego PCIe/VRAM, WDDM Residency Default Off e Zero-Alloc (`bee4cd4` + `ef84d41`)

### 11.1 Diagnóstico `-CardTimes` na Baseline (`w12-base-diag`, `76835a9`)
- `gpu_copy_avg = 44.7–49.2%` (saturação da Copy Engine via PCIe 4.0 x8 na RX 6650 XT 8 GB).
- `between lists = 3.91–6.02 ms` (até `18.52 ms` em streaming), com `behind a wait for the copy queue = 1.25–2.24 ms` (até `7.16 ms`, pico `43.8 ms`) e `layer: mip handles' copies = 0.38–10.44 ms`.

### 11.2 Otimizações Aplicadas e Validadas em A/B
- **Batch A (`bee4cd4`) — Redução massiva de CopyQueue e VRAM:**
  - **PR `#3900` (`bufobj.rs`, `host.rs`, `shadow.rs`):** upload incremental por spans sujos de 256 bytes para `bufobj` shadows (corta ~96,7% do tráfego de buffer objects, reduz staging compartilhado em ~115 MB e faz os uploads caberem no limiar direto `LARP_DIRECT_COPIES_KB=512` na graphics queue).
  - **PR `#2420` (`resource.rs`, `barriers.rs`, `descriptor/host.rs`, `fsr.rs`, `list.rs`, `passrec.rs`, `queue.rs`, `texture.rs`):** alocação sob demanda do backing UAV (`twin`) de texturas de profundidade, economizando VRAM nos 8 GB.
  - **PR `#3634` (`mips.rs`):** deduplicação de conjuntos de mips mantidos mais grossos via `ContentIndex` quando versões mais finas entram no cache.
- **Batch B (`ef84d41`) — WDDM 8 GB Residency + Zero-Alloc CPU/Recording:**
  - **`residency.rs`:** `LARP_RESIDENCY_PRIORITY` passa a default `off` (opt-in via `LARP_RESIDENCY_PRIORITY=1`/`on`), eliminando stalls síncronos de paginação VidMm no WDDM em GPUs de 8 GB.
  - **PR `#3756` (`fsr.rs`):** remove alocações temporárias (`Vec`) no dispatch do FSR.
  - **PR `#2478` (`descriptor/stage.rs`):** reusa buffer de scratch na aposentadoria de descriptors (`Order::ready`).
  - **PR `#3236` (`queue.rs`):** snapshot CoW (`Arc<Vec<usize>>`) para `WAITING` queues.
  - **PR `#2165` (`draw.rs`, `pipeline/host.rs`, `primitive.rs`):** elimina alocação de `Vec` por draw na expansão de retângulos.
- **Rejeitado por instabilidade em A/B:** `7e0a7f0` (`RAY_FLAG_SKIP_PROCEDURAL_PRIMITIVES` em `crates/larp-shader/src/emit/rayquery.rs`) causou `0x887A0006` (`DEVICE_HUNG`) aos 12,5s no driver AMD RDNA2 (`32.0.21045.29003`) e foi revertido imediatamente.

### 11.3 Validação A/B (FSR Balanced `1120×624 -> 1920×1080`, `taa=0`, `-Tuning`, 90s)
| Faixa | Baseline (`w11-dir512`, `76835a9`) | `w12-batchB` (`ef84d41`, run 1) | `w12-final-prod` (`ef84d41`, run 2) | Ganho Real vs Baseline |
| :--- | :--- | :--- | :--- | :--- |
| **Global (`>=1k draws`, `n=20`)** | `19.86 FPS` (`52.41 ms`) | `21.80 FPS` (`48.04 ms`) | **`22.28 FPS` (`47.46 ms`)** | **`+12.2%` FPS / `-4.95 ms`** |
| **Leves (`1k–2k draws`)** | `21.84 FPS` (`46.44 ms`, pico `24.6`) | `24.67 FPS` (`40.68 ms`, pico `27.0`) | **`24.68 FPS` (`41.82 ms`, pico `27.6 / 36.2 ms`)** | **`+13.0%` FPS / `-4.62 a -5.76 ms`** |
| **Médias/Pesadas (`2k–3.5k draws`)** | `16.18 FPS` (`62.10 ms`, pico `17.3`) | `17.36 FPS` (`58.14 ms`, pico `19.3`) | **`18.52 FPS` (`55.23 ms`, pico `24.7 / 40.4 ms`)** | **`+14.5%` FPS / `-6.87 ms`** |
| **Pesadas (`3.5k+ draws`)** | `13.35 FPS` (`74.80 ms`) | **`14.25 FPS` (`70.55 ms`, pico `15.3`)** | — | **`+6.7%` FPS / `-4.25 ms`** |
| **GPU 3D / Copy Engine** | `94.8%` / `49.2%` | `96.1%` / **`37.4%`** | **`96.4%` / `39.4%`** | **`+1.6 pp` 3D / `-9.8 a -11.8 pp` Copy** |
| **Tempo total (boot + 90s)** | `157.4s` | **`145.4s`** | **`149.1s`** | **`-8.3 a -12.0s`** |
| **Estabilidade** | `WORLD_OK`, `0` erros | `WORLD_OK`, `0` erros | **`WORLD_OK`, `0` erros** | Limpo |

- **Auditoria visual (`captures/w12-final-prod`):** **`9.8/10 PASS`** (zero flickering, iluminação/RTGI, sombras, texturas, geometria e legendas 100% íntegros).
