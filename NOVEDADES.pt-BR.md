# Novidades

[English](NOVEDADES.en.md) · [Español](NOVEDADES.md) · **Português**

## 1.3.0

- **Painel rápido próprio.** O volume, a internet e a bateria da barra abrem um painel do RUSTLEEN, na tela em que você clicou. Ali você muda o volume e escolhe por qual alto-falante ou fone sai o som. Se preferir o do Windows, troque em Configurações > Geral.
- **Calendário ao tocar na hora,** sob a barra em que você clicou. Com a rolagem ou as setas você muda de mês.
- **Menus do clique direito novos,** com as cores do app e um ícone em cada opção.

## 1.2.0

- **Aviso de versão nova.** Quando sai uma, ela aparece nas configurações e no menu da barra, com um botão para ir baixar. O app pergunta ao GitHub uma vez por dia, não instala nada sozinho e pode ser desativado em Configurações > Geral.
- **Áreas de trabalho virtuais na barra.** Um módulo novo mostra um ponto para cada área de trabalho virtual do Windows e marca em qual você está. Com um clique ou com a rolagem você passa para a do lado. Adicione em Configurações > Barra.
- **Busca de apps.** Alt + Espaço abre uma caixa para digitar parte do nome de um app e abri-lo com Enter. Também dá para colocar como botão na barra, e o atalho pode ser trocado ou removido em Configurações > Geral.
- **Tempo antes de esconder.** Se a barra ou o dock se escondem sozinhos, agora você escolhe quantos segundos eles esperam, em Configurações > Barra e Configurações > Dock.
- **Esconder a barra de tarefas do Windows.** Uma opção nova em Configurações > Geral a remove enquanto o RUSTLEEN está aberto, e a devolve ao sair.
- **A janela de configurações aparece no dock,** como qualquer outro app aberto. Serve para voltar a ela quando a barra de tarefas do Windows está escondida.
- **Menu Iniciar próprio.** O botão de início abre um menu do RUSTLEEN no centro da tela, com uma busca, seus apps em uma grade com os mais usados primeiro e, embaixo, os botões de configurações, bloquear, suspender, reiniciar e desligar. Reiniciar e desligar pedem um segundo clique. Se preferir o do Windows, troque em Configurações > Geral.
- **A tecla Windows abre o menu próprio,** na tela onde está o mouse. As combinações como Windows + E continuam iguais, e dá para desativar em Configurações > Geral.
- **Aviso de volume próprio.** Ao aumentar ou diminuir o volume, aparece um com as suas cores, em vez do do Windows. Você escolhe a altura, o lado, o tamanho e quanto tempo ele fica, em Configurações > Geral.
- **Sobre o teclado:** para essas duas coisas o app observa as teclas e retém a do Windows e as de volume. De cada tecla só vê se é uma dessas: não guarda nem envia o que você digita. Com as duas opções desativadas, não observa nada.
- **Correção:** os papéis de parede do Wallpaper Engine não aparecem mais repetidos na lista.
- **Correção:** com a janela de configurações aberta mas atrás de outra, a barra e o dock voltam a se esconder. Antes ficavam à vista e cobriam as janelas.
- **Correção:** a janela de configurações, ao ser maximizada, fica entre a barra e o dock. Antes a barra cobria os botões de fechar e minimizar.

## 1.1.0

O RUSTLEEN agora vem em espanhol, inglês e português.

- Começa no idioma do Windows, e dá para trocar em Geral > **Idioma**. A mudança aparece na hora.
- Os widgets da galeria, as datas, os números e o clima aparecem no idioma escolhido.
- Em inglês, as datas em números seguem a ordem do país configurado no Windows: 12/26 ou 26/12.
- Na primeira vez, o app adivinha a cidade do clima pelo fuso horário em muito mais países.
- O idioma não vai junto nas configurações salvas para compartilhar.

## 1.0.0

Primeira versão pública. Até a 0.6.4 o app se chamava Barra Nativa: o instalador o substitui e mantém as configurações, os widgets e a opção de iniciar com o Windows.

- Logo novo, de metal cromado.
- Em Geral há um botão para avisar de um erro ou pedir uma melhoria, e outro para ver o código.
- As configurações são salvas como `.rustleen`. Os arquivos `.barranativa` ainda podem ser carregados.
- Antes de carregar uma configuração, o app diz a quais páginas os widgets dela vão se conectar.

Correções:

- O papel de parede animado aparece no Windows 11 24H2 e posteriores. Antes ele ficava coberto pela foto do Windows.
- O clima chega. Antes podia ficar em “Sem conexão”, porque o serviço mandava a resposta em um formato que o Windows não entende.
- Os widgets continuam visíveis quando você mostra a área de trabalho com Win+D.
- O app abre mesmo que você tenha acabado de fechá-lo.
- Em um computador sem placa de vídeo, o papel de parede animado usa muito menos processador.

Segurança:

- Os pedidos à internet têm um tempo máximo no total, não entregam credenciais do Windows e não passam de uma página pública para um aparelho da sua rede.
- As configurações de outras pessoas só podem usar páginas `https`, e os atalhos para programas, arquivos e aparelhos da sua rede são retirados delas.
- Ao salvar uma configuração para compartilhar, os endereços que levam uma chave são retirados.
- Imagens grandes demais e desenhos SVG feitos para travar o app são recusados.
- As bibliotecas do Windows são carregadas somente da pasta do próprio Windows.
