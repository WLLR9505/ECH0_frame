# ECH0_FRAME 1.1.0

Aplicativo portátil para comparar dois instantes de um vídeo ou duas fontes locais no Windows 10/11 x64. Funciona offline. Extraia o ZIP por inteiro e abra **ech0_frame.exe**. Mantenha ffmpeg.exe e ffprobe.exe na mesma pasta.

## Aparência e filtros

O botão à esquerda de minimizar alterna entre A (automático), sol (dia) e lua (noite). A cada abertura o app começa em A e usa a hora local do Windows. O tema claro vale das 07h até antes das 18h. Os temas afetam apenas a interface.

O filtro inicial é PH0SPH0R. Role para cima para voltar um efeito ou para baixo para avançar, em ciclo. Feche os painéis e menus antes de usar a roda. O desenho de fundo acompanha a seleção enquanto não há vídeo. Os numerais usam Georgia Italic do Windows quando disponível, com alternativa sem serifa.

## Uso

1. Arraste um MP4, MOV, MKV ou WebM para o preview vazio para abrir a mesma fonte em A e B (B começa três frames atrás). Um segundo vídeo no preview substitui B ou preenche a vaga disponível.
   - No rodapé, clique em uma fonte preenchida para removê-la da sessão. O arquivo permanece no disco. Clique em um espaço vazio para escolher um único vídeo ou solte um arquivo sobre A ou B para substituir diretamente. Passe o mouse sobre A ou B para ver o nome do arquivo.
   - Com uma única fonte, a reprodução e a exportação usam o vídeo sem composição nem delays, com inversão opcional, com áudio opcional dessa fonte. Os ajustes voltam a valer quando A e B estiverem preenchidas.
   - Arraste a barra de título personalizada para mover a janela. Clique duas vezes para maximizar ou restaurar. Use as bordas para redimensionar e os botões no canto superior direito para minimizar, maximizar ou fechar.
2. Clique na prévia, use o botão ciano entre A e B ou pressione Espaço para reproduzir ou pausar. A prévia se repete automaticamente. A exportação conserva a duração de uma passagem. Arraste a barra de tempo para buscar. Ajuste os delays em frames de A, inclusive pelo valor numérico. Um valor positivo mostra um instante anterior. Antes do início e após o fim, a imagem fica no primeiro ou último quadro.
3. Selecione EXTRACTION, DIFFERENCE, CHROMATIC, THERMAL, PH0SPH0R ou ANAGLYPH. Abra **+** ou clique com a roda do mouse na prévia para ajustar as camadas. O clique direito na prévia alterna INVERT INPUT na camada selecionada (A inicialmente) ou na única fonte presente. O indicador INV identifica a fonte invertida. Inverter atua antes do efeito, portanto inverter B em EXTRACTION cancela sua inversão automática. RESET mantém delays e modo. Tab alterna a visualização limpa e Esc fecha painéis.
4. Em EXPORT selecione um caminho novo, tamanho, FPS e CRF (menor dá mais qualidade). Áudio de A é opcional e só aparece na saída. A exportação usa os ajustes do momento em que começou. Clique no progresso para cancelar. Nunca substitui arquivos existentes.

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
./dist/ech0_frame.exe --play video.mp4
```

O último teste Cargo requer os executáveis em dist/1.1.0/ e gera mídia temporária. Verifica efeitos, seek, limites, exportação, áudio, cancelamento e colisão de destino. ECH0_STATS mostra na janela a média acumulada de atualizações do preview, útil em reprodução contínua. Para conferir manualmente, zere ambos os delays com um vídeo duplicado e espere cinza médio em EXTRACTION e preto em DIFFERENCE. Teste pausa, seek, troca de fontes e cancelamento com seus vídeos.
