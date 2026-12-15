# ECH0_FRAME 0.1.0

Aplicativo portátil para comparar dois instantes de um vídeo ou duas fontes locais no Windows 10/11 x64. Funciona offline. Extraia o ZIP por inteiro e abra **ech0_frame.exe**. Mantenha ffmpeg.exe e ffprobe.exe na mesma pasta.

## Uso

1. Arraste um MP4, MOV, MKV ou WebM para a janela ou clique em A. O mesmo arquivo alimenta A e B, com B atrasada em três frames. Outro vídeo substitui B. Clique ou solte sobre cada indicador para trocar uma fonte específica.
2. Use Espaço para reproduzir ou pausar. Arraste a barra de tempo para buscar. Ajuste os delays em frames de A, inclusive pelo valor numérico. Um valor positivo mostra um instante anterior. Antes do início e após o fim, a imagem fica no primeiro ou último quadro.
3. Selecione EXTRACTION, DIFFERENCE, CHROMATIC, THERMAL, PHOSPHOR ou ANAGLYPH. Abra **+** para ajustar as camadas. Inverter atua antes do efeito, portanto inverter B em EXTRACTION cancela sua inversão automática. RESET mantém delays e modo. Tab alterna a visualização limpa e Esc fecha painéis.
4. Em EXPORT selecione um caminho novo, tamanho, FPS e CRF (menor dá mais qualidade). Áudio de A é opcional e só aparece na saída. A exportação usa os ajustes do momento em que começou. Clique no progresso para cancelar. Nunca substitui arquivos existentes.

## Compilação e distribuição

No Windows x64 com Rust estável MSVC (edição 2024, testado com Rust 1.100.1), Visual Studio Build Tools C++ e PowerShell 7, execute na raiz:

```powershell
cargo build --release --locked
pwsh -File ./package.ps1
./dist/ech0_frame.exe
```

O script monta dist/ e ECH0_FRAME-0.1.0-win64.zip na raiz. O binário isolado fica em target/release/ech0_frame.exe. O script baixa [FFmpeg Essentials](https://www.gyan.dev/ffmpeg/builds/) para target/ff.zip se necessário e verifica o SHA-256 da versão 9.1. Se o fornecedor mudar a versão, use o arquivo original em cache ou revise a nova distribuição e seu hash. Apenas a preparação da build requer downloads.

FFmpeg e FFprobe são processos externos da distribuição Gyan GPLv3. LICENSE-FFmpeg e README.txt acompanham a build com configuração e referência ao código-fonte. THIRD-PARTY.txt lista licenças Rust e avisos disponíveis, incluindo fontes. Pacote de teste local. Antes de redistribuição pública, conferir os avisos e disponibilizar o código-fonte correspondente completo dos binários GPL e componentes incluídos.

## Implementação e limites

- eframe/egui com OpenGL (Glow) para apresentação. Composição em CPU para reutilizar o mesmo código na exportação. Preview até 960×540, sem fila crescente. A redução antes da composição pode alterar detalhes, ruído e arredondamento dos offsets. Sem shaders WGSL nesta versão.
- FFmpeg reamostra os timestamps na grade de FPS médio de A (fallback 30). A define duração e canvas. B é centralizada com barras. Mudar o FPS de saída repete ou omite amostras dessa grade. Fontes VFR extremas, anamórficas e HDR não foram validadas. Arquivos precisam de duração identificável. A leitura inicial dos metadados é síncrona.
- RGB de 8 bits codificado, sem linearização nem gestão HDR. EXTRACTION mistura A e B invertida em partes iguais por padrão. DIFFERENCE usa diferença absoluta por canal. Mudanças de luz, ruído e tremores também aparecem. Saída MP4 libx264 por software, yuv420p com padding par e áudio AAC opcional.
- Medição pontual no Windows, working set em MiB. Janela vazia 144, acima da meta de 100 MB. Em reprodução de testsrc2 H.264 1080p30 de 4 s duplicado, aproximadamente 30 atualizações/s e 288 MiB somando app e dois FFmpeg (302 MB decimais). GPU dedicada 29/32 MiB em repouso/reprodução e compartilhada cerca de 67 MiB. Amostra curta em uma máquina, sem garantia para vídeos reais. Executável 4,7 MiB e pasta portátil cerca de 217 MiB.

## Testes

```powershell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo test --release -- --include-ignored
$env:ECH0_STATS = "1"
./dist/ech0_frame.exe --play video.mp4
```

O último teste Cargo requer os executáveis em dist/ e gera mídia temporária. Verifica efeitos, seek, limites, exportação, áudio, cancelamento e colisão de destino. ECH0_STATS mostra na janela a média acumulada de atualizações do preview, útil em reprodução contínua. Para conferir manualmente, zere ambos os delays com um vídeo duplicado e espere cinza médio em EXTRACTION e preto em DIFFERENCE. Teste pausa, seek, troca de fontes e cancelamento com seus vídeos.
