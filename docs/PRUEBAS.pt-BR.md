# O que foi testado e o que falta

[English](PRUEBAS.en.md) · [Español](PRUEBAS.md) · **Português**

## Em um Windows de verdade

A cada mudança, o GitHub usa o app em três computadores: Windows 11 (em um processador ARM), Windows Server 2025, que tem a mesma base do Windows 11, e Windows Server 2022, que tem a mesma base do Windows 10. Neles se confere que:

- o app é instalado, é atualizado enquanto está aberto e, ao ser removido, não deixa arquivos, atalhos nem entradas no registro;
- a barra, o dock e os widgets aparecem, inclusive ao mostrar a área de trabalho com Win+D;
- o papel de parede animado fica atrás dos ícones;
- o clima e o dólar chegam;
- ele recupera configurações corrompidas, e abre de novo mesmo que tenha acabado de ser fechado;
- em repouso, com seis widgets, usa menos de 1 % de um núcleo do processador. A memória ficou entre 6 e 16 MB. Em um PC com duas telas já foi vista perto de 30 MB.

Em um PC com Windows 11 e duas telas com escalas diferentes também foram verificados, com versões anteriores:

- Os logos de 343 páginas: 333 entregaram algum, e 287 um de 48 pontos ou mais.
- Os ícones dos 168 apps instalados.
- Os avisos do Windows, simulados: volume, alto-falantes, suspender e reativar, tema, monitores e reinícios do Explorador de Arquivos. A memória e os recursos não aumentaram.
- A velocidade da internet e a capa do Spotify em pausa.

## Em um simulador

No Wine, que imita o Windows:

- Cada controle das configurações e do editor de widgets foi acionado. Em cada um se conferiu que a mudança é salva, desfeita e refeita.
- O app foi usado ao acaso, com cliques e teclas misturados com avisos do Windows.
- Ele recebeu arquivos, imagens e respostas da internet corrompidos de propósito.
- Foi verificado em telas de 1366 × 768 a 2560 × 1600, uma delas na vertical, e com escalas de 100 % a 200 %.
- As configurações, o editor de widgets e os menus foram percorridos em espanhol, inglês e português, para ver se cada texto cabe no seu lugar. Também se trocou de idioma com o app aberto.

## O que falta

Os computadores do GitHub não têm placa de vídeo, som nem bateria, então os itens abaixo não foram verificados. Se você puder testar algum, [conte como foi](https://github.com/Peepklas/rustleen/issues/new/choose):

- Tudo, em um Windows 10 de verdade.
- Quanto os papéis de parede animados exigem de uma placa de vídeo.
- Se o papel de parede volta quando a placa de vídeo reinicia, e se o Wallpaper Engine obedece.
- Se o app abre de novo sozinho depois de um erro.
- A capa do que toca no navegador, e a do Spotify enquanto toca.
- Se as ondas acompanham a música.
- A mudança de tamanho de um widget ao passá-lo para uma tela com outra escala.
- Se as fotos do celular aparecem na posição certa.
