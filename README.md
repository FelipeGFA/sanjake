# SANJAKE

**SANJAKE** é uma camada de compatibilidade que roda títulos do Xbox Series nativamente no Windows, a partir de arquivos que você fornece. O projeto é focado em desempenho em **AMD Radeon** (RX 6000, RX 7000 e RX 9000) e também funciona em NVIDIA e Intel.

**Este repositório não contém arquivos, códigos ou assets do jogo.** Você fornece a sua própria cópia. O SANJAKE não é afiliado nem endossado pelo desenvolvedor ou publicadora do jogo.

---

## Início rápido

1. Descompacte o pacote em uma pasta nova e vazia. Atualizando? Use outra pasta e copie a pasta `data\` antiga para manter saves e configurações.
2. Abra `SANJAKE.cmd` ou `launcher.cmd`.
3. No launcher, em **Jogo**, escolha a pasta que contém `game_scarlett_master.exe`.
4. Use os perfis da **Visão geral** (ou **Ver sugestão** para este PC), ajuste o que quiser e clique em **Jogar**.

A primeira execução compila os shaders para a sua placa. Isso pode levar de 10 a 30 minutos; o jogo mostra o andamento. As próximas aberturas são rápidas.

Durante o jogo: **F10** abre as configurações gráficas, **F9** mostra o painel de desempenho.

| Sua placa | Console que o launcher sugere |
|---|---|
| 12 GB ou mais | Xbox Series X: imagem completa |
| 8–10 GB | Xbox Series S: menos detalhe, texturas um nível abaixo |

Em notebooks ou PCs com vídeo integrado: em **Configurações do Windows → Sistema → Tela → Gráficos**, defina `bin\sanjake.exe` como **Alto desempenho**.

---

## O launcher

O SANJAKE usa um launcher próprio em **Tauri + HTML** (`launcher/`), com identidade visual SANJAKE. Ele reúne as opções do SANJAKE e recursos dos launchers da comunidade.

| Página | O que tem |
|---|---|
| **Visão geral** | Resumo da configuração, perfis gráficos, sugestão para este PC, ajustes rápidos e status |
| **Jogo** | Pasta do jogo, console, resolução, janela, FPS, upscaler, geração de quadros, baixa latência, texturas, loja offline e mais |
| **Imagem** | Exposição, gama, HDR, TAA, anti-aliasing, upscaler, efeitos de tela e opções de imagem do F10 |
| **Qualidade** | Sombras, iluminação, reflexos, água, ray tracing e opções internas do jogo |
| **Mundo** | População, distâncias de detalhe, vegetação, água, veículos e texturas |
| **Memória e áudio** | Streaming, DirectStorage, threads de renderização, ganho e reverberação de áudio |
| **GPU e CPU** | Diagnóstico, pipelines, núcleos, prioridade e opções avançadas |
| **Shaders** | Substituições DXIL, tradução de shaders e correções por GPU |
| **Teclado & controles** | Controles, mouse, DualSense, SDL3 e teclas (`bindings.ini`) |
| **Ferramentas** | Benchmark Series S, logs, ZIP de diagnóstico, cache, mods, saves, pastas e variáveis extras |

O launcher grava as opções em `options.ini`, o console em `launcher.ini`, as teclas em `bindings.ini`, as preferências em `launcher-ui.ini` e os ajustes gráficos em `%LOCALAPPDATA%\sanjake\data\7952987A\settings.ini`.

---

## Compilando o launcher

O launcher fica em `launcher/`:

```powershell
launcher\build.cmd build
```

Isso gera `SANJAKE.exe` na raiz (e copia `WebView2Loader.dll`). Para rodar os testes do launcher:

```powershell
launcher\build.cmd test
```

## Compilando a camada

Windows 10/11 x64, Rust (`rust-toolchain.toml` escolhe a versão), ferramentas C++ do Visual Studio e Windows SDK (`dxc.exe`).

```powershell
cargo build --release -p sanjake
```

Copie `target\release\sanjake.exe` para `bin\sanjake.exe`. As variáveis `SANJAKE_*` estão em [docs/environment-variables.md](docs/environment-variables.md).

---

## Algo deu errado?

| Sintoma | O que fazer |
|---|---|
| Travou enquanto os shaders eram compilados (RX 9000, `amdxc64.dll`) | Corrigido na 4.6. Em builds antigas, use **GPU e CPU → Largura da wave → 32**. |
| Travou logo após os shaders ou depois: `exit -2005270523` (placa de vídeo perdida) | Mantenha **GPU e CPU → Diagnóstico da GPU** ligado: o SANJAKE aprende com a falha e evita na próxima. Ainda acontece? Envie os logs. |
| Engasgos curtos ao dirigir | **GPU e CPU → Espera por pipeline → 8 ms** |
| Mapa ou menu de pausa fica azul (placas de 8 GB) | Corrigido na 4.6; senão, use `stream_budget = default` em `options.ini`. |
| Geração de quadros FSR engasga, pisca ou mostra quadros pretos | **GPU e CPU → Ritmo dos quadros → Desligado** e desligue o Anti-Lag global da AMD para o `sanjake.exe`. |
| "memory allocation of ... bytes failed" | Deixe o arquivo de paginação do Windows como "Gerenciado pelo sistema" (o SANJAKE precisa de cerca de 11 GB). |
| RX 5000, Vega ou GTX 10 | Não suportadas: são necessários mesh shaders (RX 6000 / RTX 2000 ou mais novas). |

**Relatando um bug:** no launcher, use **Ferramentas → Exportar ZIP** (o seu usuário do Windows é removido do arquivo) e anexe o ZIP junto com placa, versão do driver, CPU, RAM e console.

> **Nunca execute comandos ou scripts postados em comentários de issues**, especialmente linhas com `iex`, `irm` ou `powershell`. Contas automatizadas publicam malware disfarçado de correção.

---

## Créditos e licença

- **[larpcity/larp](https://github.com/larpcity/larp)** e **[gamingwithhomie/larp](https://github.com/gamingwithhomie/larp)**, e seus contribuidores, bases deste projeto.
- **[VIctory](https://github.com/Marvisak/VIctory)** por Marvisak e contribuidores.
- **[Darner](https://github.com/tyr0nsur/Darner)** (DualSense, ícones de botões, câmera com mouse) e **MrEikka/jaxe** (correções RX 6000).
- Comunidade e colaboradores do projeto original e dos forks que inspiraram recursos do launcher.

Licenciado sob **GPL-3.0-or-later**. Veja [LICENSE](LICENSE) e [NOTICE](NOTICE).
