# SANJAKE

Abra `SANJAKE.cmd` ou `launcher.cmd` na raiz. O launcher é uma janela **Tauri + HTML** (`SANJAKE.exe` na raiz; fontes em `launcher/src-tauri` e `launcher/ui`).

A interface tem página própria para cada área: Visão geral, Jogo, Imagem, Qualidade, Mundo, Memória e áudio, GPU e CPU, Shaders, Teclado & controles e Ferramentas. O rodapé mostra o estado (pronto, alterações não salvas ou salvando) e os botões **Salvar** e **Jogar**; os ajustes são salvos automaticamente ao alterar um campo.

## O que muda ao salvar

- `options.ini`: opções de inicialização e chaves `SANJAKE_*` (o `bin/launch.ps1` lê no início de cada partida).
- `launcher.ini`: console selecionado (`x` ou `s`).
- `bindings.ini`: teclas do mouse e teclado no formato Darner (validadas antes de gravar).
- `launcher-ui.ini`: preferências do launcher (fechar ao jogar, backup de saves, checagem de memória, qualidade ultra, variáveis extras e pastas de dados/cache).
- `game-dir.txt`: pasta do jogo, atualizada ao escolher outra pasta.
- `%LOCALAPPDATA%\sanjake\data\7952987A\settings.ini`: ajustes gráficos compartilhados com o F10. Opções experimentais ficam em `[untested]`; as demais em `[picture]`.

Em **Jogo → Edições e complementos**, Ultimate Edition e Vice City Pack começam desligados. O campo opcional aceita IDs alfanuméricos separados por vírgulas, sem repetição. Na próxima execução, o launcher passa a seleção ao XStore offline em `SANJAKE_OWNED`. Isso não baixa arquivos, não realiza compras e não altera a conta da loja.

## Perfis e sugestão

A Visão geral traz os perfis **Desempenho**, **Equilíbrio** e **Qualidade**, além dos perfis extras **Leve**, **Balanceado**, **Alto**, **PS5 Pro** e **Para este PC**. Cada perfil mostra as mudanças antes de aplicar. A sugestão para este PC usa GPU, VRAM, tela, RAM e threads detectados.

## Ferramentas

- **Benchmark Series S**: executa `scripts/run-rx6650xt-auto.ps1` com CardTimes, sem capturas e sem XeSS FG, e guarda o histórico dos quatro últimos logs `logs\auto-*.log`.
- **Logs**: abre a pasta `logs` e gera um ZIP de diagnóstico sem o nome de usuário do Windows.
- **Cache de shaders**: mede o tamanho, abre a pasta e limpa o cache.
- **Mods DLL/ASI**: liga/desliga o carregamento e mods individualmente na pasta `mods` (renomeando para `.off`).
- **Saves e pastas**: backup automático opcional antes de jogar, pasta de saves/dados e cache personalizados, e variáveis extras `SANJAKE_NOME=valor`.

## Teste

Execute `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-sanjake.ps1` na raiz. O teste roda os testes Rust do launcher, confere a sintaxe de `bin/launch.ps1` e de `launcher/ui/app.js`. Não abre o jogo.
