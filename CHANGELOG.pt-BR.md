# Registro de alterações

Notas de versão do SANJAKE em português. O histórico anterior à 0.1.1 está em [CHANGELOG.md](CHANGELOG.md).

## [Unreleased]

### Adicionado
- **Atualizações do launcher.** **Suporte → Atualizações** mostra a versão instalada, procura uma release mais nova no GitHub ao abrir (a opção **Versões de teste** inclui pré-releases) e, quando há uma, oferece **Atualizar para vX**: baixa o zip do Windows, confere o SHA-256 publicado, instala por cima da pasta de release mantendo saves, configurações, cache, mods e DLLs baixadas, e oferece reiniciar o launcher. Pasta de código-fonte não é sobrescrita.

### Alterado
- **Notas de versão vêm do changelog.** O workflow de release monta o corpo da GitHub Release a partir de `CHANGELOG.md` e `CHANGELOG.pt-BR.md` e falha antes de compilar se a seção da tag faltar; o CI confere a versão atual.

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
