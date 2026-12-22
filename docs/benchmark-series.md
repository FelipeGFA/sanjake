# Séries de benchmark no SANJAKE

No launcher, selecione uma rota gravada, escolha 1, 2, 3, 5 ou 10 execuções medidas e clique em **Reproduzir benchmark**. Marque **Aquecimento extra** para abrir o jogo uma vez antes das medições. O aquecimento também percorre a rota inteira. Para interromper, encerre o jogo durante a reprodução. Uma execução sem aquecimento mantém o relatório individual.

O exemplo abaixo usa a rota 1 e abre o jogo quatro vezes. A linha de comando aceita de 1 a 10 medições. Use uma etiqueta nova para cada série.

```powershell
./scripts/run-benchmark.ps1 -Mode replay -Route 1 -Runs 3 -Warmup -Tag teste-A
```

Em `logs/benchmark/teste-A`, consulte `report.json` para os resultados completos, `report.txt` para o resumo e `series.csv` para comparar as tentativas. Cada subpasta contém o relatório individual e os arquivos de coleta. Aguarde o encerramento do processo antes de usar o resultado. O resumo é atualizado entre execuções.

## Como interpretar

- Cada tentativa usa um processo novo e reutiliza o cache configurado. O aquecimento não garante que todos os pipelines estejam compilados.
- A série calcula a mediana de cada métrica das reproduções válidas. Com duas amostras centrais usa a média das duas. MAD é a mediana das distâncias absolutas ao FPS mediano. A faixa mostra os menores e maiores FPS médios. Os picos exibidos no resumo são medianas dos picos individuais.
- As taxas de quadros acima de 33, 50 e 100 ms usam a duração de cada medição. O arquivo bruto de tempos pode incluir carregamento. A pontuação exige o resultado do motor para a janela da rota.
- Uma falha de relógio ou de coleta invalida a tentativa. As demais tentativas agendadas continuam. A série fica incompleta se faltar uma medição. Falha no aquecimento, mudança dos arquivos monitorados ou encerramento do jogo pelo usuário interrompe a sequência.

## Comparar versões

Repita o procedimento com a mesma versão para obter o controle A2. Depois execute a versão candidata B. Mantenha driver, adaptador, geração de quadros, cache inicial, limite de FPS e configurações do jogo equivalentes.

```powershell
./scripts/compare-benchmark-series.ps1 -Baseline logs/benchmark/teste-A -Control logs/benchmark/teste-A2 -Candidate logs/benchmark/teste-B
```

O controle é opcional. O comparador exige séries completas, mesma rota, mesmo número de medições e mesma escolha de aquecimento. Compara os hashes da rota e dos arquivos de configuração do launcher presentes no início. A2 exige também o mesmo executável. Os deltas percentuais usam 100 × (valor comparado − referência) / referência. Para FPS, positivo é melhor. Para tempos e travadas por minuto, negativo é melhor.

O método adapta a coleta repetida e a comparação A/A2/B do Vodka às rotas do SANJAKE. Não inclui o gravador externo VIrage, as pistas externas, a validação visual por MP4 nem o isolamento de caches por versão. Configurações internas do jogo, variáveis de ambiente e driver não entram nos hashes. Não use a comparação sozinha para concluir que a qualidade visual foi preservada.
