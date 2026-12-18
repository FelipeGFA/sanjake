<p align="center">
  <img src="launcher/ui/costa.svg" width="520" alt="">
</p>

<h1 align="center">SANJAKE</h1>

<p align="center">
  <strong>Rode títulos do Xbox Series no Windows, com foco em AMD Radeon.</strong>
</p>

<p align="center">
  <a href="README.md" lang="en">English</a> &nbsp;·&nbsp; <strong>Português (Brasil)</strong>
</p>

<p align="center">
  <a href="https://github.com/FelipeGFA/sanjake/releases"><strong>Baixar</strong></a> &nbsp; / &nbsp;
  <a href="#primeiros-passos">Primeiros passos</a> &nbsp; / &nbsp;
  <a href="#solução-de-problemas">Solução de problemas</a> &nbsp; / &nbsp;
  <a href="#créditos">Créditos</a>
</p>

---

O SANJAKE é uma camada de compatibilidade para Windows 10 e 11 de 64 bits. O foco são as placas Radeon RX 6000, 7000 e 9000. Também há suporte a placas NVIDIA e Intel. A placa precisa ser compatível com mesh shaders.

**Você precisa ter sua própria cópia do jogo.** Este repositório não inclui arquivos, código nem recursos do jogo. O SANJAKE é independente da desenvolvedora e da publicadora.

## Primeiros passos

O launcher segue o idioma do Windows — português do Brasil em sistemas em português e inglês nos demais — e pode ser trocado a qualquer momento pelo seletor de idioma na barra de título. Os nomes abaixo são os da interface em português.

1. **Extraia o ZIP para Windows** em uma pasta vazia. Se estiver atualizando, guarde a pasta antiga e copie a pasta `data\` dela para a nova instalação para preservar seus jogos salvos e ajustes.
2. **Abra o `SANJAKE.exe`** na pasta que acabou de extrair. Se o launcher pedir a localização do jogo, clique em **Escolher pasta** e selecione a pasta que contém `game_scarlett_master.exe`.
3. **Escolha os ajustes.** Para receber uma recomendação, clique em **Ajustar para este PC**. Confira as mudanças e clique em **Aplicar sugestão** ou cancele para manter os ajustes atuais.
4. **Clique em Jogar agora**. Na primeira vez, o jogo compila os shaders para a sua placa de vídeo. Acompanhe o progresso na tela.

Durante o jogo, pressione <kbd>F9</kbd> para alternar entre os painéis de desempenho ou <kbd>F10</kbd> para abrir os ajustes gráficos.

## Onde encontrar cada opção

| Quero… | Onde clicar |
| --- | --- |
| Jogar ou conferir meus ajustes atuais | **Início** |
| Escolher entre mais fluidez e melhor qualidade de imagem | **Perfis** |
| Mudar a resolução, o modo de tela ou o limite de quadros | **Ajustes → Básico** |
| Configurar controle, teclado ou mouse | **Controles** |
| Conferir a instalação, testar o desempenho ou exportar registros | **Suporte** |

Se o notebook tiver duas placas de vídeo, abra **Configurações do Windows → Sistema → Tela → Gráficos** e selecione **Alto desempenho** para `bin\sanjake.exe`.

## Solução de problemas

| O que aconteceu | O que tentar |
| --- | --- |
| O launcher pede a pasta de novo | Abra a pasta escolhida e confira se `game_scarlett_master.exe` está nela, fora das subpastas. |
| O jogo dá pequenas travadas ao dirigir | Em **Ajustes → Desempenho**, teste **Espera por pipeline → 8 ms**. Alguns objetos podem aparecer com um quadro de atraso. |
| A tela pisca ou fica preta com a geração de quadros do FSR | Em **Ajustes → Desempenho → Ritmo dos quadros**, escolha **Desligado**. Desative também o AMD Anti-Lag para `sanjake.exe`. |
| Aparece o erro de vídeo `-2005270523` | Ative **Ajustes → Desempenho → Diagnóstico da GPU** e exporte os registros se o erro se repetir. |
| Aparece a mensagem `memory allocation of ... bytes failed` | Deixe o tamanho do arquivo de paginação do Windows como **Gerenciado pelo sistema**. |

**Precisa relatar um problema?** Clique em **Suporte → Exportar ZIP**. Revise o arquivo antes de anexá-lo ao [relato do problema](https://github.com/FelipeGFA/sanjake/issues). Descreva o que aconteceu, como repetir o erro e informe placa de vídeo, versão do driver, processador, memória RAM e console selecionado.

> Nunca execute comandos ou scripts publicados em comentários de issues. Scripts maliciosos podem se apresentar como correções.

<details>
<summary><strong>Compilação e arquivos de configuração</strong></summary>

Instale o Rust, as ferramentas de compilação C++ do Visual Studio e o SDK do Windows. Confira se o compilador de shaders do DirectX (`dxc.exe`) está disponível. Execute os comandos na raiz do repositório.

```powershell
cargo build --release -p sanjake
launcher\build.cmd build
launcher\build.cmd test
```

Copie `target\release\sanjake.exe` para `bin\sanjake.exe`. A compilação do launcher coloca `SANJAKE.exe` e `WebView2Loader.dll` na raiz do repositório.

| Ajustes | Arquivo |
| --- | --- |
| Execução | `options.ini` |
| Console | `launcher.ini` |
| Teclas | `bindings.ini` |
| Launcher | `launcher-ui.ini` |
| Gráficos | `%LOCALAPPDATA%\sanjake\data\7952987A\settings.ini` |

[Variáveis de ambiente](docs/environment-variables.md)

</details>

## Créditos

Agradecemos especialmente às equipes e aos colaboradores dos projetos abaixo pelas implementações que contribuíram para o SANJAKE.

<p align="center">
  <a href="https://github.com/ka1qux/clancy-larp"><strong>clancy-larp</strong></a> &nbsp; · &nbsp;
  <a href="https://github.com/skuza-oss/vodka"><strong>vodka</strong></a> &nbsp; · &nbsp;
  <a href="https://git.gtahub.st/ByBogdy/victory-bogdy"><strong>victory-bogdy</strong></a><br>
  <a href="https://github.com/VGLALALA/vodka-rdna"><strong>vodka-rdna</strong></a> &nbsp; · &nbsp;
  <a href="https://github.com/iceboerg00/larp-amd"><strong>larp-amd</strong></a> &nbsp; · &nbsp;
  <a href="https://github.com/fablinoo/kelvaroq"><strong>Kelvaroq</strong></a>
</p>

O SANJAKE tem como base o trabalho de [larpcity/larp](https://github.com/larpcity/larp) e [gamingwithhomie/larp](https://github.com/gamingwithhomie/larp). Agradecemos também a Marvisak e aos colaboradores de [VIctory](https://github.com/Marvisak/VIctory), à equipe do [Darner](https://github.com/tyr0nsur/Darner) pelo suporte ao DualSense, pelos ícones de botões e pelo controle da câmera com o mouse, e a MrEikka/jaxe pelas correções para a série RX 6000.

---

<p align="center"><a href="LICENSE">GPL-3.0-or-later</a></p>
