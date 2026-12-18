# SANJAKE

Abra `SANJAKE.cmd` ou `launcher.cmd` na raiz. O launcher é uma janela **Tauri + HTML** (`SANJAKE.exe` na raiz; fontes em `launcher/src-tauri` e `launcher/ui`).

A interface tem as páginas **Início**, **Perfis**, **Ajustes**, **Controles** e **Suporte**. Em **Ajustes** ficam as abas Básico, Imagem, Detalhes, Mundo, Som e memória, Desempenho e Shaders. O rodapé mostra o estado (pronto, alterações não salvas ou salvando) e os botões **Salvar** e **Jogar**; os ajustes são salvos automaticamente ao alterar um campo. O idioma do launcher segue o idioma do Windows (português do Brasil ou inglês) e pode ser trocado no seletor da barra de título; a escolha fica salva.

## O que muda ao salvar

- `options.ini`: opções de inicialização e chaves `SANJAKE_*` (o `bin/launch.ps1` lê no início de cada partida).
- `launcher.ini`: console selecionado (`x` ou `s`).
- `bindings.ini`: teclas do mouse e teclado no formato Darner (validadas antes de gravar).
- `launcher-ui.ini`: preferências do launcher (fechar ao jogar, backup de saves, checagem de memória, qualidade ultra, variáveis extras e pastas de dados/cache).
- `game-dir.txt`: pasta do jogo, atualizada ao escolher outra pasta.
- `%LOCALAPPDATA%\sanjake\data\7952987A\settings.ini`: ajustes gráficos compartilhados com o F10. Opções experimentais ficam em `[untested]`; as demais em `[picture]`.

Em **Ajustes → Básico → Edições e complementos**, Ultimate Edition e Vice City Pack começam desligados. O campo opcional aceita IDs alfanuméricos separados por vírgulas, sem repetição. Na próxima execução, o launcher passa a seleção ao XStore offline em `SANJAKE_OWNED`. Isso não baixa arquivos, não realiza compras e não altera a conta da loja.

## Perfis e sugestão

A página **Perfis** traz os perfis **Desempenho**, **Equilíbrio** e **Qualidade**, além dos perfis extras **Leve**, **Balanceado**, **Alto**, **PS5 Pro** e **Para este PC**. Cada perfil mostra as mudanças antes de aplicar. A sugestão para este PC usa GPU, VRAM, tela, RAM e threads detectados.

## Suporte e ferramentas

- **Benchmark**: em **Suporte → Teste de desempenho e resultados**, **Começar benchmark** inicia o jogo com o preset/console atuais gravando a rota (`SANJAKE_BENCH_AUTO_RECORD`) e fechando ao fim da duração informada (0 = sem limite, até sair). **Reproduzir benchmark** escolhe uma rota gravada no menu suspenso e a reproduz no motor. `scripts\run-benchmark.ps1` usa o `bin\launch.ps1`, coleta quadros, memória e GPU e chama `scripts\benchmark-report.ps1`, que grava `logs\benchmark\<tag>\report.json` e `report.txt`; o resultado aparece no launcher assim que o jogo fecha. As rotas ficam em `%LOCALAPPDATA%\sanjake\data\benchmark\route-*.txt`.
- **Logs**: abre a pasta `logs` e gera um ZIP de diagnóstico sem o nome de usuário do Windows.
- **Cache de shaders**: mede o tamanho, abre a pasta e limpa o cache.
- **Mods DLL/ASI**: liga/desliga o carregamento e mods individualmente na pasta `mods` (renomeando para `.off`).
- **Saves e pastas**: backup automático opcional antes de jogar, pasta de saves/dados e cache personalizados, e variáveis extras `SANJAKE_NOME=valor`.

## Teste

Execute `powershell -NoProfile -ExecutionPolicy Bypass -File scripts\test-sanjake.ps1` na raiz. O teste roda os testes Rust do launcher, confere a sintaxe de `bin/launch.ps1`, de `launcher/ui/app.js` e de `launcher/ui/i18n.js`. Não abre o jogo.

## Notas de versão

Antes de criar a tag, adicione a seção `## [X.Y.Z] - AAAA-MM-DD` em `CHANGELOG.md` e em `CHANGELOG.pt-BR.md`. O workflow `Release` monta o corpo da release com `tools/release_notes.py` a partir das duas seções e falha antes de compilar se alguma delas faltar; o CI e `scripts\test-sanjake.ps1` também conferem a versão atual em `VERSION`. Para conferir localmente:

    python -I tools/release_notes.py --tag vX.Y.Z --check
    python -I tools/release_notes.py --tag vX.Y.Z --out notas.md

Para atualizar as notas de uma release já publicada: `gh release edit vX.Y.Z --notes-file notas.md --repo FelipeGFA/sanjake`.
