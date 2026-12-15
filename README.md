<p align="center">
  <img src="assets/icon.png" width="96" height="96" alt="Ícone do ECH0_FRAME, um E inclinado com rastro verde">
</p>
<h1 align="center">ECH0_FRAME</h1>
<p align="center"><strong>Veja o que mudou entre dois quadros de um vídeo.</strong><br>
Windows 10 e 11 · x64 · Offline · v1.1.0</p>
<p align="center">
  <a href="https://github.com/WLLR9505/ECH0_frame/releases/download/v1.1.0/ECH0_FRAME-1.1.0-Setup-x64.exe"><strong>Baixar instalador (.exe)</strong></a> ·
  <a href="https://github.com/WLLR9505/ECH0_frame/releases/download/v1.1.0/ECH0_FRAME-1.1.0-win64.zip">Versão portátil (.zip)</a> ·
  <a href="https://github.com/WLLR9505/ECH0_frame/releases/tag/v1.1.0">Notas da versão</a>
</p>

## Como o movimento aparece

O ECH0_FRAME sobrepõe dois instantes do mesmo vídeo ou compara duas gravações. No exemplo abaixo, a fonte **A** mostra o instante atual e **B** mostra o que aconteceu três quadros antes. A 30 FPS, isso equivale a 0,1 segundo.

| Vídeo original | PH0SPH0R · B com atraso de 3 quadros |
|:---:|:---:|
| ![Anéis azuis e dourados sobre uma grade fixa](docs/images/original.png) | ![Os contornos em movimento aparecem em verde e a grade desaparece](docs/images/resultado.png) |

Repare na grade ao fundo. Como ela permanece no mesmo lugar, fica preta. O filtro realça em verde as diferenças de luminosidade dos anéis. Tremores de câmera e mudanças de iluminação também podem aparecer.

**Experimente em um minuto.** Abra o aplicativo e arraste um vídeo para a prévia. Ele ocupa A e B automaticamente, sem duplicar o arquivo no disco. Clique na imagem para reproduzir. Zere o atraso de B e depois volte a +03 FR para ver a diferença.

## Mapa da interface

![Captura do ECH0_FRAME com sete marcações verdes para tema, prévia, tempo, atrasos, efeitos, fontes e exportação](docs/images/mapa.png)

| Nº | Controle | Como usar |
|:--:|---|---|
| **1** | Tema | Alterne entre **A** (automático), sol e lua. No automático, o tema claro vai das 07h às 18h, pelo relógio do Windows. |
| **2** | Prévia | Clique para reproduzir ou pausar. A prévia se repete em loop. Use **Tab** para ocultar ou restaurar os controles. |
| **3** | Tempo | Arraste o marcador para ir a outro instante. À direita ficam a posição atual e a duração total. |
| **4** | Atrasos A e B | Ajuste as barras ou edite o número de quadros (**FR**). Valores positivos mostram um instante anterior. Valores negativos adiantam a fonte. |
| **5** | Efeito e parâmetros | Escolha um filtro na lista ou gire a roda do mouse. O botão **+** abre os ajustes da camada. |
| **6** | Fontes e reprodução | Passe o cursor sobre **A** ou **B** para ver o nome do arquivo. Clique para remover a fonte ou arraste outro vídeo sobre ela para substituí-la. O botão ciano e a barra de espaço alternam entre reproduzir e pausar. |
| **7** | Exportação | Clique em **EXPORT** para salvar um MP4. O loop da prévia não altera a duração do arquivo. |

## Ajustar e exportar

| Parâmetros · tema claro | Exportação · tema escuro |
|:---:|:---:|
| [![Painel PARAMETERS aberto com a camada B selecionada e o filtro EXTRACTION](docs/images/ajustes.png)](docs/images/ajustes.png) | [![Painel EXPORT com destino, resolução, FPS, qualidade e áudio](docs/images/exportar.png)](docs/images/exportar.png) |
| Clique com a roda do mouse na prévia para abrir ou fechar o painel. Selecione **A** ou **B** e ajuste posição, cor e inversão. | Escolha um nome novo, resolução, FPS e qualidade. Um **CRF** menor aumenta a qualidade. Ative o áudio se desejar e clique em **GERAR MP4**. |

- **Clique direito na prévia** alterna **INVERT INPUT** na camada selecionada, inicialmente A. A marca **INV** identifica a fonte invertida. Em EXTRACTION, inverter B cancela a inversão automática do efeito.
- **RESET** restaura os ajustes sem mudar o filtro nem os atrasos. **Esc** fecha os painéis. Com os menus fechados, use a roda para percorrer EXTRACTION, DIFFERENCE, CHROMATIC, THERMAL, PH0SPH0R e ANAGLYPH.
- **Um segundo vídeo** solto na prévia substitui B ou preenche a vaga disponível. Com apenas uma fonte, a inversão continua disponível, mas a composição e os atrasos ficam inativos.
- **Ao exportar**, o aplicativo usa os ajustes do início da operação e o áudio opcional de A ou da única fonte. Clique no progresso para cancelar. Os arquivos existentes são preservados.

## Instalação

Execute o instalador e abra **ECH0_FRAME** pelo menu Iniciar. Se preferir a versão portátil, extraia o ZIP inteiro e mantenha **ech0_frame.exe**, **ffmpeg.exe** e **ffprobe.exe** na mesma pasta. Ambos os pacotes incluem suporte a MP4, MOV, MKV e WebM, conforme os codecs do arquivo.

## Compilação e distribuição

No Windows x64 com Rust estável MSVC (edição 2024, testado com Rust 1.100.1), Visual Studio Build Tools C++ com Windows SDK e PowerShell 7, execute na raiz:

```powershell
cargo build --release --locked
pwsh -File ./package.ps1
./dist/1.1.0/ech0_frame.exe
```

O script monta dist/1.1.0/ e ECH0_FRAME-1.1.0-win64.zip na raiz. O binário isolado fica em target/release/ech0_frame.exe. O script baixa [FFmpeg Essentials](https://www.gyan.dev/ffmpeg/builds/) para target/ff.zip se necessário e verifica o SHA-256 da versão 9.1. Se o fornecedor mudar a versão, use o arquivo original em cache ou revise a nova distribuição e seu hash. O arquivo .zip.sha256 permite conferir a integridade do pacote. Apenas a preparação da build requer downloads.

FFmpeg e FFprobe são processos externos da distribuição Gyan GPLv3. LICENSE-FFmpeg e README.txt acompanham a build com configuração e referência ao código-fonte. THIRD-PARTY.txt lista licenças Rust e avisos disponíveis, incluindo fontes. Antes de redistribuição pública, conferir os avisos e disponibilizar o código-fonte correspondente completo dos binários GPL e componentes incluídos.

## Implementação e limites

- eframe/egui com OpenGL (Glow) para apresentação. Composição em CPU para reutilizar o mesmo código na exportação. Preview até 960×540, sem fila crescente. A redução antes da composição pode alterar detalhes, ruído e arredondamento dos offsets. Sem shaders WGSL nesta versão.
- FFmpeg reamostra os timestamps na grade de FPS médio de A (fallback 30). A define duração e canvas quando presente. B assume essa função quando está sozinha. B é centralizada com barras. Mudar o FPS de saída repete ou omite amostras dessa grade. Fontes VFR extremas, anamórficas e HDR não foram validadas. Arquivos precisam de duração identificável. A leitura inicial dos metadados é síncrona.
- RGB de 8 bits codificado, sem linearização nem gestão HDR. EXTRACTION mistura A e B invertida em partes iguais por padrão. DIFFERENCE usa diferença absoluta por canal. Mudanças de luz, ruído e tremores também aparecem. Saída MP4 libx264 por software, yuv420p com padding par e áudio AAC opcional.
- Medição de referência da versão 0.1.0 no Windows, working set em MiB. Janela vazia 144, acima da meta de 100 MB. Em reprodução de testsrc2 H.264 1080p30 de 4 s duplicado, aproximadamente 30 atualizações/s e 288 MiB somando app e dois FFmpeg (302 MB decimais). GPU dedicada 29/32 MiB em repouso/reprodução e compartilhada cerca de 67 MiB. Amostra curta em uma máquina, sem garantia para vídeos reais. Executável 4,7 MiB e pasta portátil cerca de 217 MiB.

## Identidade visual

O ícone do aplicativo é um E inclinado com três rastros verdes à esquerda. O arquivo assets/icon.ico contém dez tamanhos de 16 a 256 px. A barra de título usa assets/icon.png. Para gerar novamente os dois arquivos, execute `pwsh -File tools/icon.ps1`.

## Testes

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --release -- --include-ignored
$env:ECH0_STATS = "1"
./dist/1.1.0/ech0_frame.exe --play video.mp4
```

O último teste Cargo requer os executáveis em dist/1.1.0/ e gera mídia temporária. Verifica efeitos, seek, limites, exportação, áudio, cancelamento e colisão de destino. ECH0_STATS mostra na janela a média acumulada de atualizações do preview, útil em reprodução contínua. Para conferir manualmente, zere ambos os delays com um vídeo duplicado e espere cinza médio em EXTRACTION e preto em DIFFERENCE. Teste pausa, seek, troca de fontes e cancelamento com seus vídeos.
