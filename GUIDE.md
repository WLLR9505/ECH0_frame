# ECH0_FRAME — Especificação de desenvolvimento

## Objetivo

Desenvolver uma aplicação desktop portátil, leve e offline, escrita em Rust, para extração de movimento por composição temporal de vídeos, inspirada na técnica de Posy. Não é um editor de vídeo completo: o foco é importar, experimentar, visualizar e exportar com o mínimo de interações.

Referências conceituais:
- https://youtu.be/NSS6yAMZF78
- https://youtu.be/woj4vfMLpao

## Requisitos técnicos

- Rust como linguagem principal; Windows 10/11 x64 como plataforma inicial.
- Preferir interface nativa com egui/eframe e renderização GPU via wgpu, evitando Electron e servidores locais.
- Utilizar FFmpeg para decodificação e codificação, com dependências distribuídas junto ao aplicativo quando necessárias. Não exigir instalação manual de Rust, FFmpeg ou Node.js pelo usuário final.
- Utilizar shaders WGSL ou pipeline equivalente para composição em tempo real. Manter preview e exportação visualmente equivalentes.
- Separar UI, decodificação, sincronização, composição e exportação em módulos.
- Limitar filas e caches de frames; não carregar vídeos inteiros na RAM. Liberar recursos ao trocar fontes, cancelar exportação ou fechar o aplicativo.
- Priorizar inicialização rápida, baixo consumo de memória e ausência de atividades desnecessárias em repouso. Metas iniciais, não garantias: menos de 100 MB de RAM em repouso e menos de 300 MB durante preview 1080p, medidos incluindo processos auxiliares; documentar desvios e VRAM separadamente.
- Não utilizar rede, telemetria ou serviços externos durante o uso.
- Verificar licenças das dependências e da distribuição do FFmpeg.

## Fluxo principal

1. Abrir o aplicativo e arrastar um vídeo para a área de visualização.
2. O vídeo é automaticamente utilizado como fonte A e B, sem duplicar o arquivo em disco.
3. Arrastar um segundo vídeo substitui B; permitir substituir A ou B individualmente pelos respectivos indicadores de fonte.
4. Reproduzir as duas fontes sobrepostas em uma única visualização, com controles independentes de deslocamento temporal.
5. Escolher um efeito, ajustar seus parâmetros e visualizar o resultado imediatamente.
6. Exportar o vídeo processado para um novo arquivo, sem modificar as fontes.

## Interface

Estética inspirada no Marathon, exclusivamente monocromática: preto, branco e tons de cinza. Essa restrição vale para a interface, não para as cores dos vídeos.

```text
┌─ ECH0_FRAME ──────────────────────────── □ × ┐
│ A / SOURCE_01            B / SOURCE_02       │
│ ┌──────────────────────────────────────────┐ │
│ │                                          │ │
│ │                                          │ │
│ │              VIDEO OUTPUT                │ │
│ │                                          │ │
│ │                                          │ │
│ └──────────────────────────────────────────┘ │
│ ▶  ━━━━━━━━━━●━━━━━━━━━━━━━━━━  00:12 / 00:48│
│ A  ━━━━━━━━━━●━━━━━━━━━━━━━━━━         00 FR │
│ B  ━━━━━━━━━━━━━●━━━━━━━━━━━━━        +03 FR │
│ [ EXTRACTION ▾ ]     [ + ]      [ EXPORT ↗ ] │
└──────────────────────────────────────────────┘
```

- Preview único, central e dominante (meta aproximada de 80% da janela em tamanho normal). Preservar proporção e usar letterbox quando necessário.
- Exibir somente indicadores das fontes, play/pause, barra de reprodução, tempo, dois sliders de delay, seletor de efeito, botão de ajustes e exportação.
- Sem menu tradicional, abas, timeline multicamadas, biblioteca ou barras extensas de ferramentas.
- Fundo #080808, painéis #141414, bordas #333333, texto #FFFFFF, texto secundário #777777. Seleção branca com texto preto. Tipografia técnica, monoespaçada e legível; cantos retos e sliders com marcadores retangulares.
- Área vazia com instrução discreta de arrastar vídeos. Indicadores A/B com nome abreviado e tooltip com nome completo.
- TAB alterna modo de preview limpo; ESC fecha painéis; espaço alterna reprodução. Não capturar atalhos quando um campo de texto estiver em edição.

### Painel avançado (oculto por padrão)

O botão [+] abre um painel compacto, sem transformar a aplicação em editor convencional. Selecionar A ou B para editar parâmetros da camada.

```text
┌─ PARAMETERS ──────────────────── × ┐
│ LAYER          [ A ] [ B ]         │
│ OPACITY     ━━━━━━━━━●━━━━     50% │
│ INTENSITY   ━━━━━━━━━━━●━━    100% │
│ OFFSET X    ━━━━━━●━━━━━━━     0PX │
│ OFFSET Y    ━━━━━━●━━━━━━━     0PX │
│ HUE         ━━━━━━●━━━━━━━     0°  │
│ INVERT      [■]                    │
│ GRAYSCALE   [□]                    │
│ [ RESET ]                          │
└────────────────────────────────────┘
```

Opacidade controla a contribuição relativa da camada B; intensidade controla o ganho do efeito composto. Os demais parâmetros são independentes por camada. Exibir apenas parâmetros pertinentes ao efeito selecionado. Reset restaura os valores padrão do efeito.

## Reprodução e composição

- Usar uma única referência temporal de reprodução. A e B possuem delays independentes, positivos ou negativos, ajustáveis por frames da timeline de saída (valor numérico visível, ajuste fino de 1 frame).
- Convenção: delay positivo atrasa a fonte, isto é, amostra em t − delay. Para vídeo duplicado, iniciar A = 0 e B = +3 frames; estes são defaults ajustáveis.
- Buscar frames por timestamp real, inclusive em vídeos com FPS diferentes ou variável. Não presumir correspondência de índices entre fontes diferentes.
- Na primeira versão, utilizar resolução/proporção da fonte A como canvas e FPS nominal da fonte A como referência (30 FPS se não determinável). Ajustar B ao canvas preservando proporção; permitir offsets X/Y.
- Duração inicial baseada na fonte A. Fora do intervalo válido de uma fonte, manter seu primeiro ou último frame; aplicar a mesma regra na exportação.
- Play/pause e seek devem operar nas duas fontes sincronizadamente. Preview pode descartar frames para manter responsividade, nunca a exportação.

## Efeitos iniciais

Implementar seis modos na v0.1.0:

| Efeito | Comportamento |
| --- | --- |
| EXTRACTION (padrão) | Técnica Posy: sobreposição a 50% de B invertida sobre A. Regiões idênticas tornam-se cinza médio; diferenças permanecem visíveis. |
| DIFFERENCE | Diferença absoluta por canal; regiões idênticas tornam-se pretas. |
| CHROMATIC | Separação cromática das diferenças entre fontes. |
| THERMAL | Mapeamento de cores conforme magnitude da diferença. |
| PHOSPHOR | Diferença luminosa verde sobre fundo preto, inspirada em CRT. |
| ANAGLYPH | Composição vermelho/ciano das duas fontes. |

Para canais normalizados entre 0 e 1, o efeito clássico é `0.5 * A + 0.5 * (1 - B)` e Difference é `abs(A - B)`. Aplicar a inversão padrão do modo clássico uma única vez; o controle de inversão manual deve ter comportamento explícito e sem inversão acidental duplicada. Documentar espaço de cor e garantir consistência entre preview e exportação. Alterações de iluminação, tremores, ruído e desalinhamento também geram diferenças: não se trata de detecção semântica de movimento.

Efeitos adicionais como Ghost, Edge, Binary, Frozen e Emboss ficam para versões futuras. Não bloquear a entrega inicial por eles.

## Exportação

- Botão EXPORT abre painel compacto com caminho de destino, resolução (original por padrão), FPS (da timeline por padrão) e qualidade.
- Saída inicial MP4/H.264, yuv420p para compatibilidade, com dimensões pares quando necessário.
- Exportar a composição efetiva incluindo delays, filtros e ajustes. Gerar todos os frames de saída em ordem, por timestamp.
- Áudio da fonte A opcional (desativado por padrão nesta proposta); se ativado, respeitar seu delay e a duração de saída.
- Exibir progresso e permitir cancelamento sem congelar a UI. Remover arquivos temporários e preservar arquivos existentes; pedir confirmação antes de sobrescrever uma saída.
- Usar arquivo temporário e só publicar o resultado final após exportação bem-sucedida. Nunca sobrescrever arquivos de origem.
- Não anunciar aceleração de codificação por hardware sem verificar disponibilidade; oferecer fallback por software.

## Git Flow (obrigatório)

- `main`: somente versões estáveis e lançamentos.
- `develop`: integração do desenvolvimento.
- `feature/<nome>`: novas funcionalidades, a partir de develop, retornando a develop.
- `fix/<nome>`: correções durante o desenvolvimento, a partir de develop.
- `release/<versão>`: preparação do lançamento a partir de develop; ao concluir, integrar em main e develop, criar tag em main.
- `hotfix/<nome>`: correções urgentes de produção, a partir de main; integrar em main e develop (e release ativa quando aplicável).

Inspecionar o repositório e as branches existentes antes de iniciar. Não apagar histórico, sobrescrever mudanças do usuário, usar force push ou recriar branches existentes. Se o repositório estiver vazio, inicializar a estrutura Git Flow. Não desenvolver diretamente em main. Usar commits pequenos e descritivos, preferencialmente Conventional Commits. Criar `.gitignore` adequado para Rust, artefatos de build e vídeos locais. Versionar Cargo.lock, documentação e configuração do projeto. Não versionar mídia de teste pesada ou segredos. Não efetuar push remoto sem solicitação ou autorização existente.

Branches sugeridas:
- `feature/app-shell`
- `feature/video-sources`
- `feature/realtime-compositor`
- `feature/filters`
- `feature/video-export`
- `release/0.1.0`

## Entrega inicial — v0.1.0

Entregar uma aplicação funcional, não apenas um mockup. Implementar o fluxo completo, a interface monocromática, os seis efeitos, os ajustes básicos e a exportação. Preparar build otimizada para Windows x64 (`cargo build --release`, no target apropriado) e pacote portátil com executável e dependências necessárias. Não exigir configuração manual do usuário. Um instalador não é obrigatório.

Criar README.md com instruções de compilação, execução, distribuição e dependências. Registrar limitações conhecidas e decisões técnicas. Incluir instruções de teste e caminho real dos artefatos gerados.

### Critérios de aceitação

- Abrir sem internet e sem instalação manual de ferramentas de desenvolvimento.
- Importar MP4, MOV, MKV e WebM quando suportados pelos codecs distribuídos; apresentar erro compreensível para arquivos incompatíveis.
- Um vídeo é duplicado virtualmente e um segundo substitui B.
- Com fontes idênticas e delays zerados, EXTRACTION resulta em cinza médio e DIFFERENCE em preto (tolerância de arredondamento).
- Alterar ambos os delays durante a reprodução e visualizar o efeito; testar pausa e seek.
- Testar vídeos com diferentes FPS, resoluções e durações, bem como início e fim da timeline.
- Verificar os seis filtros, reset e painel avançado oculto por padrão.
- Exportar MP4 reproduzível, com resultado equivalente ao preview, sem alterar as fontes; testar cancelamento e falhas.
- Executar `cargo fmt --check`, `cargo clippy` e `cargo test`; incluir testes unitários de composição, mapeamento temporal e limites de parâmetros.
- Medir RAM, VRAM, fluidez e tamanho do pacote em cenários reais; não declarar metas cumpridas sem medição.
- Gerar build de release para teste e informar seu caminho. Caso o ambiente não permita build ou validação Windows, registrar a limitação e fornecer comandos reproduzíveis, sem alegar teste realizado.

## Diretriz final

LOCAL. MINIMAL. REALTIME.

Manter a simplicidade acima da quantidade de recursos. Não adicionar contas, nuvem, editor multicamadas, IA, plugins ou menus complexos. Priorizar primeiro a técnica clássica funcionando de ponta a ponta; integrar os demais modos sem comprometer a leveza. As escolhas de bibliotecas, defaults temporais e formatos são propostas técnicas iniciais e podem ser ajustadas mediante justificativa documentada, preservando os requisitos de UX e Git Flow.
