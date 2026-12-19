# Explicit engine switches shared by the launcher and automated runs.
$engineSettings = [ordered]@{
    crowd_density = 'Mundo','Densidade de pedestres (%)','50,75,100','Ajusta a população de pedestres nas versões compatíveis. 100 mantém a densidade original.'
    traffic_density = 'Mundo','Densidade de tráfego (%)','50,75,100','Ajusta o tráfego ambiente nas versões compatíveis. 100 mantém a densidade original.'
    game_language = 'Imagem','Idioma do jogo','pt-br,en-us,es-es,es-mx,fr-fr,de-de,it-it,pl-pl,ru-ru,ja-jp,ko-kr,zh-cn,zh-tw','Substitui o idioma do sistema para o texto e as legendas do jogo. Depende dos idiomas disponíveis.'
    hdr = 'Imagem','HDR10 (requer HDR no Windows)','0,1','Solicita saída HDR10. O monitor precisa aceitar HDR e o Windows precisa estar em modo HDR.'
    hdr_paper_white = 'Imagem','Branco da interface (nits)','80,100,150,200,250,300,400,500','Ajusta o brilho de referência dos elementos SDR da interface em HDR. O padrão é 150 nits.'
    hdr_max_nits = 'Imagem','Pico de brilho (nits)','400,600,800,1000,1200,1500,2000,4000','Substitui o brilho máximo informado pela tela HDR. Use o pico suportado pelo seu monitor.'
    even_pacing = 'Imagem','Intervalo regular entre quadros','0,1','Mantém um intervalo mínimo entre o início dos quadros para reduzir variações de ritmo.'
    async_compute = 'Memória e áudio','Fila de computação assíncrona','0,1','Permite usar uma fila de computação separada na GPU. É independente do ajuste experimental do jogo.'
    dstorage_cache_gb = 'Memória e áudio','Cache DirectStorage (GB)','1,2,4,8,16,32,64','Limita o espaço em disco para dados decodificados pelo DirectStorage. Ao atingir o limite, o cache para de receber entradas.'
    fsr_version = 'Imagem','Versão do FSR','4.1.2,3.1.6,2.3.4,modified','Solicita uma versão do reconstrutor FSR disponível na instalação. O FSR 4.1 modificado (INT8), depois de baixado, aparece como opção. Não altera o gerador de quadros.'
    adaptive_heaps = 'Imagem','Heaps adaptativos (experimental)','0,1','1 ajusta os heaps à folga da VRAM. Pode reduzir o FPS. 0 desativa.'
    rt_minimize = 'Imagem','Reduzir memória do ray tracing','0,1','1 solicita estruturas estáticas menores. O custo de percorrer os raios pode aumentar. 0 desativa.'
    stream_pressure = 'Imagem','Redução automática de texturas','0,1','0 preserva o detalhe solicitado em todas as distâncias. 1 reduz o detalhe quando falta memória.'
    no_speed_drop = 'Imagem','Preservar texturas em velocidade','0,1','1 evita reduzir o detalhe ao dirigir. 0 restaura a redução por velocidade.'
    mip_bias = 'Imagem','Viés de mipmap','-2,-1.5,-1,-0.5,0,0.5,1,1.5,2','Desloca o nível de detalhe escolhido pelos filtros de textura. Valores negativos favorecem mais detalhe e positivos suavizam.'
    vsync = 'Imagem','V-Sync','0,1','Sincroniza a apresentação dos quadros com a atualização vertical do monitor.'
    no_tearing = 'Imagem','Bloquear tearing','0,1','Impede o uso do modo que permite cortes horizontais na imagem durante a apresentação.'
    anisotropy = 'Imagem','Filtragem anisotrópica 16x','2,4,8,16','Desligada por padrão: a do próprio jogo (2x a 8x). Ligada: chão, ruas e paredes vistos de lado ficam nítidos mais longe. Custa um pouco de desempenho (cerca de 3 a 5% numa RX 7800 XT em 1440p)'
    dlss_preset = 'Imagem','Modelo DLSS','a,b,c,d,e,f,g,h,i,j,k,l,m,n,o','Solicita o modelo de reconstrução DLSS pela letra do perfil. Só se aplica ao usar DLSS.'
    depth_of_field = 'Imagem','Profundidade de campo','0,1','Controla o desfoque de objetos fora do plano de foco. A mudança exige nova inicialização.'
    vignette = 'Imagem','Vinheta','0,1','Controla o escurecimento periférico aplicado na composição final da imagem.'
    dark_edges = 'Imagem','Bordas escuras','0,1','Controla o efeito de bordas escuras separadamente da vinheta.'
    heat_haze = 'Imagem','Distorção de calor','0,1','Controla a distorção visual que simula ar aquecido.'
    stretch = 'Imagem','Esticar imagem','0,1','Permite esticar a imagem para preencher a área de exibição.'
    controls = 'Teclado','Dispositivo de entrada','auto,mnk,pad','Escolhe a entrada automática, mouse e teclado (mnk) ou controle (pad).'
    hide_pad_cursor = 'Teclado','Ocultar cursor no controle','0,1','Oculta o cursor ao usar o controle.'
    ds_touchpad = 'Teclado','Touchpad do controle','off,map,auto,split','Map ativa gestos no mapa. Auto inclui deslizes direcionais. Split também separa os cliques esquerdo e direito.'
    prompts = 'Teclado','Ícones dos comandos','auto,xbox,playstation,keys','Escolhe os ícones mostrados nas instruções de comando sem remapear os botões.'
    mouse_sens = 'Teclado','Sensibilidade do mouse','0.25,0.5,0.75,1,1.25,1.5,2,3','Multiplica a velocidade da câmera pelo mouse. O valor 1 mantém a sensibilidade original.'
    mouse_invert_y = 'Teclado','Inverter eixo Y','0,1','Troca o sentido vertical do movimento da câmera com o mouse.'
    wheel_scroll_invert = 'Teclado','Inverter rolagem','0,1','Inverte o sentido dos comandos da roda do mouse.'
    vehicle_auto_center = 'Teclado','Centralizar câmera no veículo','auto,0,1','Controla se a câmera volta a se alinhar ao veículo durante a condução.'
    ds_triggers = 'Teclado','Gatilhos DualSense','auto,0,1','Permite a resistência adaptativa dos gatilhos em controles DualSense compatíveis.'
    ds_trigger_strength = 'Teclado','Resistência dos gatilhos','strong,medium,weak,off','Define a força da resistência dos gatilhos adaptativos do DualSense.'
    ds_lightbar = 'Teclado','Luz DualSense','dynamic,off,blue,red,amber,magenta,white','Escolhe uma cor fixa, iluminação dinâmica ou luz desligada na barra do DualSense.'
    ds_haptics = 'Teclado','Resposta tátil DualSense','auto,0,1','Controla a resposta tátil do DualSense em dispositivos compatíveis.'
    haptics_gain_db = 'Teclado','Ganho tátil (dB)','0,4,6,8,10,12,14','Amplifica o sinal tátil em decibéis. Zero mantém o ganho original.'
    panel_scale = 'Ferramentas','Escala do painel (%)','50,60,70,80,90,100,110,120,130,140,150','Muda o tamanho do painel de desempenho F9. O valor 100 mantém a escala original.'
    panel_corner = 'Ferramentas','Posição do painel','top-left,top-right,bottom-left,bottom-right','Posiciona o painel F9 em um dos quatro cantos da tela.'
    panel_opacity = 'Ferramentas','Opacidade do painel (%)','0,25,50,75,100','Controla a opacidade do painel F9. Em 100% o fundo é opaco.'
    panel_color = 'Ferramentas','Cor do painel','black,plum,graphite,navy,petrol,forest,wine,violet,brown,midnight','Escolhe a cor de fundo do painel de desempenho.'
    panel_small_detail = 'Ferramentas','Detalhes do painel compacto','0,1','Mostra informações adicionais no modo compacto do painel F9.'
}
$storePacks = [ordered]@{
    store_ultimate = 'Ultimate Edition','9PN4LLBR8RCH','Simula a Ultimate Edition no XStore offline. Não baixa o conteúdo nem altera a conta da loja.'
    store_vice_city = 'Vice City Pack','9PLVSSH8849X','Simula o Vice City Pack no XStore offline. Não instala arquivos nem realiza compras.'
}
function Get-StoreIds($text) {
    foreach ($item in ([string]$text).Split(',')) {
        $id = $item.Trim().ToUpperInvariant()
        if (!$id) { continue }
        if ($id -cnotmatch '^[A-Z0-9]+$') { throw 'Separe os IDs da loja por vírgulas. Use apenas letras e números.' }
        $id
    }
}
function Set-EngineOptions($options) {
    $ids = @(
        foreach ($key in $storePacks.Keys) {
            if ($options[$key] -eq 'on') { $storePacks[$key][1] }
            elseif ($options[$key] -and $options[$key] -ne 'off') { throw "SANJAKE: $key" }
        }
        Get-StoreIds $options.store_owned
    )
    $env:SANJAKE_OWNED = ($ids | Select-Object -Unique) -join ','
    foreach ($key in $engineSettings.Keys) {
        $value = $options[$key]
        if ($null -eq $value -or $value -eq 'default') { continue }
        if ($value -notin $engineSettings[$key][2].Split(',')) { throw "SANJAKE: $key = $value" }
        Set-Item -Path ("env:SANJAKE_" + $key.ToUpperInvariant()) -Value $value
    }
}
