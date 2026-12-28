# Guia de uso

[English](GUIA.en.md) · [Español](GUIA.md) · **Português**

- [Personalizar](#personalizar)
- [Idioma](#idioma)
- [Barra e dock](#barra-e-dock)
- [Widgets](#widgets)
- [Música e capas](#música-e-capas)
- [Imagens dos apps](#imagens-dos-apps)
- [Papéis de parede](#papéis-de-parede)
- [Com o Seelen UI](#com-o-seelen-ui)
- [Salvar e compartilhar seu estilo](#salvar-e-compartilhar-seu-estilo)
- [Se algo der errado](#se-algo-der-errado)
- [O que ele não faz](#o-que-ele-não-faz)

## Personalizar

Quando você abre o app, as configurações aparecem. Também dá para chegar a elas clicando com o botão direito na barra, no dock ou em um widget. As mudanças aparecem na hora, e **Desfazer** (Ctrl+Z) vale para todas.

| Aba | O que se muda |
| --- | --- |
| Aparência | 12 estilos prontos, modo claro ou escuro, cores, fonte, cantos e bordas |
| Barra | Quais itens ela leva, de que lado e em que ordem; em cima ou embaixo; em ilhas, inteira ou sem fundo; textos personalizados; data e hora |
| Dock | Embaixo ou nas laterais, tamanho, espaços, transparência, quanto aumenta ao passar o mouse, a marca dos apps abertos e a imagem de cada app |
| Widgets | Adicionar da galeria, mudar os que você já tem ou montar um do zero |
| Papel de parede | Animados, suas fotos e vídeos, ou o Wallpaper Engine |
| Geral | Iniciar com o Windows, o idioma, em quais telas aparece, salvar ou carregar a configuração, avisar de um erro e fechar o app |

A barra e o dock podem ser desligados separadamente, por exemplo para usar só os widgets.

## Idioma

O RUSTLEEN vem em espanhol, inglês e português. Começa no idioma do Windows, e dá para trocar em Geral > **Idioma**. A mudança aparece na hora.

- Os widgets da galeria saem no idioma escolhido. Os que você já tem na área de trabalho não mudam: são seus, e dizem o que você escreveu.
- As datas, os nomes dos dias e os números seguem o costume de cada idioma.
- Se o seu Windows estiver em outro idioma, o app começa em inglês.

## Barra e dock

| Onde | Ação | Resultado |
| --- | --- | --- |
| Dock | Clique em um app | Abre o app, traz para a frente ou minimiza |
| Dock | Clique com o botão do meio | Abre outra janela |
| Dock | Arrastar um ícone | Muda a ordem |
| Dock | Botão direito em um app | Janelas do app, fixar, remover, trocar a imagem e fechar |
| Barra | Clique em **RAM** | Compara com o Seelen UI |
| Barra | Rolagem ou clique no volume | Muda o volume, ou abre o painel rápido |
| Barra | Rolagem ou clique nas áreas de trabalho virtuais | Passa para a do lado |
| Teclado | Alt + Espaço | Abre a busca de apps |

Se você escolher ocultar a barra e o dock, eles aparecem quando você leva o mouse até a borda da tela onde eles ficam. Dali mesmo já dá para clicar, sem precisar mirar no ícone. Eles não aparecem por cima de um jogo ou de um vídeo em tela cheia.

## Widgets

A galeria traz 23 prontos: relógios, clima, música, capa, calendário, estado do computador, bateria, notas, tarefas, atalhos, fotos, contagem regressiva, dólar e outros. Um clique coloca o widget na área de trabalho.

Na área de trabalho:

- É só arrastá-los para mover, e eles grudam nas bordas e uns nos outros.
- Para aumentar, use o ponto que aparece no canto quando você passa o mouse.
- Nas notas e nas tarefas você escreve direto. As listas longas rolam com a rodinha do mouse.
- Com o botão direito você os personaliza, duplica, deixa por cima das janelas ou remove.

Cada widget é feito de peças, então qualquer um pode ser desmontado no editor. Com **Em branco** você monta um do zero com 15 tipos de peça: texto, barra, anel, gráfico, imagem, forma, relógio, calendário, clima, previsão, ondas de música, botão, nota, tarefas e atalhos.

Os textos aceitam dados que mudam sozinhos, como `{hora}`, `{temperatura}` ou `{cpu}`. O editor oferece esses dados com um clique. O dado `{dato}` é lido de onde você quiser:

- Um endereço de internet. Se ele responder em JSON, você indica qual parte usar, como `rates.CLP`.
- Um arquivo de texto do computador. O widget muda poucos segundos depois que você salva o arquivo.

Os nomes dos dados são escritos do mesmo jeito nos três idiomas:

| Dado | O que mostra |
| --- | --- |
| `{hora}` | Hora |
| `{fecha_larga}` | Data completa |
| `{saludo}` | Saudação |
| `{usuario}` | Seu nome |
| `{temperatura}` | Temperatura |
| `{cpu}` | Processador |
| `{cancion}` | Música |
| `{dato}` | Dado da internet |
| `{hora_segundos}` | Hora com segundos |
| `{h}` | Só a hora |
| `{min}` | Minutos |
| `{seg}` | Segundos |
| `{ampm}` | AM ou PM |
| `{fecha}` | Data curta |
| `{dia_semana}` | Dia da semana |
| `{dia}` | Número do dia |
| `{mes}` | Mês |
| `{año}` | Ano |
| `{artista}` | Artista |
| `{clima}` | Como está o tempo |
| `{sensacion}` | Sensação térmica |
| `{maxima}` | Máxima |
| `{minima}` | Mínima |
| `{lluvia}` | Chance de chuva |
| `{humedad}` | Umidade |
| `{ciudad}` | Cidade |
| `{ram}` | Memória |
| `{ram_usada}` | Memória usada |
| `{disco}` | Disco |
| `{disco_libre}` | Disco livre |
| `{bajada}` | Download |
| `{subida}` | Upload |
| `{bateria}` | Bateria |
| `{volumen}` | Volume |
| `{encendido}` | Tempo ligado |
| `{faltan_dias}` | Dias que faltam |

## Música e capas

O dock, os widgets e a barra mostram a capa do que está tocando, com o ícone do player em um canto. Funciona com o Spotify, com o navegador e com qualquer programa que informe ao Windows o que está tocando.

- Se houver vários players abertos, o app acompanha o que está tocando.
- Quando a música muda, a capa é confirmada durante alguns segundos, porque muitos players entregam primeiro a anterior.
- Se a música não tiver capa, o ícone do player aparece no lugar.
- O Spotify deixa de entregar a capa quando é aberto com a música pausada. Por isso o app se lembra da última que viu.
- O cartão do dock e os widgets com fundo **Capa** usam as cores dela.

## Imagens dos apps

Cada app, pasta ou página tem a sua própria imagem:

- As páginas usam o logo delas, que é pedido à própria página. O app procura o mais nítido que ela oferecer, mesmo que seja um desenho em SVG.
- Os serviços do Google dividem o mesmo endereço e pedem login antes de mostrar qualquer coisa, por isso é usado o logo que o Google publica para cada um.
- Os ícones muito pequenos, ou que foram ampliados, vão sobre uma placa para não ficarem borrados. A placa é clara ou escura conforme o ícone, para que ele se destaque.
- Os apps que abrem por meio de outro programa, como os jogos da Steam ou os do Overwolf, mostram o próprio ícone, e não o do programa que os abre.
- Há páginas que bloqueiam programas e não entregam o logo. Essas ficam com o ícone do seu navegador.
- Você pode pôr outra imagem em qualquer um: em Dock > **Seus apps**, com o botão direito no dock, ou no editor dos atalhos. Servem fotos, ícones e outros programas.

## Papéis de parede

O app traz seis papéis de parede animados, com cores e velocidade à sua escolha. Também usa suas fotos e vídeos como papel de parede, e pode controlar o Wallpaper Engine, se você o tiver instalado. Eles pausam quando uma janela os cobre ou quando o computador está na bateria.

Eles rodam a 30 quadros por segundo. Os de manchas suaves são desenhados com menos pontos que a tela, o que fica igual aos olhos e exige menos da placa de vídeo. Em um computador sem placa, ou que esteja sem o driver dela, o Windows a imita com o processador: nesse caso o desenho é mais simples e atualizado dez vezes por segundo, para não atrasar o resto.

## Com o Seelen UI

Na primeira vez, o app lê a configuração do [Seelen UI](https://github.com/eythaann/Seelen-UI), se você o tiver, sem modificá-la: os apps fixados, as medidas do dock, o que fica oculto e se a hora usa AM e PM. Dá para repetir isso em Geral > **Trazer meus apps e medidas**.

Enquanto o Seelen UI estiver aberto e mostrando a barra ou o dock dele, os do RUSTLEEN se escondem para não ficar por cima. Eles continuam visíveis com as configurações abertas, para você testar as mudanças. Dá para desativar isso em Geral.

### Comparar a RAM

1. Deixe o Seelen UI aberto e espere um minuto para ele se estabilizar.
2. Clique em **Comparar RAM**, em Geral.
3. **Copiar resultado** deixa os números na área de transferência.

O número é a memória privada em uso, medida do mesmo jeito para os dois. No Seelen UI entram na conta o programa dele, o serviço dele e os processos do WebView2 que dependem dele. Os programas que você abrir pelo dock dele não entram.

O Seelen UI faz mais coisas que este app. Para comparar de igual para igual, deixe ativos nele só a barra e o dock.

## Salvar e compartilhar seu estilo

Geral > **Salvar em um arquivo** salva as cores, a barra, o dock e os widgets. Se houver notas, tarefas, fotos ou atalhos, o app pergunta antes: **Sim** inclui tudo e serve como backup, e **Não** deixa esses itens de fora para você poder compartilhar.

Ao carregar um arquivo, o app diz a quais páginas os widgets dele vão se conectar. Se o arquivo trouxer atalhos para programas, arquivos ou aparelhos da sua rede, o app pergunta se foi você quem o salvou. Se for de outra pessoa, ele é carregado sem esses atalhos.

## Se algo der errado

- **As configurações se corrompem:** ao lado de cada arquivo fica uma cópia da versão anterior, terminada em `.anterior`. Se o principal não puder ser lido, a cópia é usada.
- **O app fecha por causa de um erro:** ele abre de novo sozinho e anota o erro em `errores.txt`, junto das configurações. Se cair logo depois de abrir, ou cinco vezes seguidas, mostra o erro em vez de insistir.
- **O papel de parede animado some:** isso acontece quando a placa de vídeo reinicia, por exemplo ao atualizar o driver. O papel de parede se refaz sozinho. Se não der certo depois de várias tentativas, o app avisa e fica o do Windows.
- **O clima não aparece:** o widget e as configurações dizem o motivo. Pode ser que a cidade não tenha sido encontrada, que não haja conexão ou que o serviço tenha respondido com um erro.

As configurações ficam em `%APPDATA%\RUSTLEEN`. Se o problema continuar, [conte aqui](https://github.com/Peepklas/rustleen/issues/new/choose).

## O que ele não faz

Não traz a bandeja do sistema, o seletor de teclado nem um painel de Bluetooth. Também não esconde a barra de tarefas do Windows: se ela estiver à vista, o dock fica em cima dela.
