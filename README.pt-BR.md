<p align="center"><img src="docs/imagenes/logo.png" width="180" alt="Logo do RUSTLEEN: um R cromado com uma estrela"></p>

<h1 align="center">RUSTLEEN</h1>

<p align="center"><a href="README.md">English</a> · <a href="README.es.md">Español</a> · <b>Português</b></p>

Uma barra, um dock, widgets e papéis de parede animados para Windows 10 e 11. É escrito em Rust, não carrega um navegador por dentro e tudo é personalizado em uma única janela. Vem em espanhol, inglês e português.

[![Vídeo do RUSTLEEN, de 47 segundos](docs/imagenes/pt/video.jpg)](https://peepklas.github.io/rustleen/pt/#video)

**[Baixar](https://github.com/Peepklas/rustleen/releases/latest/download/Instalar-RUSTLEEN.exe)** · [Página para testar os papéis de parede e o dock](https://peepklas.github.io/rustleen/pt/) · [Guia de uso](docs/GUIA.pt-BR.md) · [Avisar de um erro ou pedir uma melhoria](https://github.com/Peepklas/rustleen/issues/new/choose)

## O que ele traz

- **Barra:** hora, janela ativa, música, clima, volume, bateria e mais. Você escolhe o que vai nela, de que lado e em que ordem.
- **Dock:** seus apps com a imagem de cada um, a marca dos que estão abertos e a capa do que está tocando.
- **Widgets:** 23 prontos para usar. Cada um pode ser desmontado, e você também pode montar os seus.
- **Papéis de parede:** seis animados, suas fotos e vídeos, ou o Wallpaper Engine, se você tiver.
- **Estilos:** 12 para começar. Depois dá para mudar as cores, a fonte, as bordas e os cantos.
- **Idiomas:** espanhol, inglês e português. Começa no idioma do Windows, e dá para trocar nas configurações.

![A área de trabalho com a barra em cima, o dock embaixo, quatro widgets e o papel de parede Aurora](docs/imagenes/pt/escritorio.jpg)

| | |
| --- | --- |
| ![Página Aparência das configurações](docs/imagenes/pt/apariencia.png) | ![Página Barra das configurações](docs/imagenes/pt/barra.png) |
| ![Página Widgets das configurações](docs/imagenes/pt/widgets.png) | ![Página Papel de parede das configurações](docs/imagenes/pt/fondo.png) |

As capturas de tela são do app rodando em um simulador de Windows, com apps e músicas inventados.

## Instalar

1. Baixe o [`Instalar-RUSTLEEN.exe`](https://github.com/Peepklas/rustleen/releases/latest/download/Instalar-RUSTLEEN.exe). É sempre a versão mais recente.
2. Abra o arquivo. Ele não pede permissão de administrador: instala só na sua conta, deixa um atalho na Área de Trabalho e outro no menu Iniciar, e abre.

Para atualizar, abra o instalador novo. Suas configurações e seus widgets são mantidos. Para remover o app: Configurações > Aplicativos > Aplicativos instalados > RUSTLEEN.

Até a versão 0.6.4 este app se chamava **Barra Nativa**. Se você o tem, o instalador o substitui e mantém as suas configurações.

### Se o Windows bloquear

O programa ainda não tem assinatura digital, por isso o Windows pode avisar que não o conhece. Se o **Controle Inteligente de Aplicativos** estiver ativado, o Windows bloqueia o programa e não deixa abrir uma exceção.

Não desative essa proteção só por causa deste app: enquanto ela está desativada, o Windows deixa de barrar programas desconhecidos. O que falta é o RUSTLEEN ter uma assinatura.

### Conferir o download

O GitHub monta cada versão a partir deste código e deixa um atestado assinado. Com o [GitHub CLI](https://cli.github.com) você pode conferir se o seu arquivo é esse mesmo:

```
gh attestation verify Instalar-RUSTLEEN.exe --repo Peepklas/rustleen
```

## Privacidade

Não tem contas, publicidade nem estatísticas de uso. Só se conecta à internet para isto:

- **Clima:** a cidade que você escreveu é enviada ao [Open-Meteo](https://open-meteo.com).
- **Dólar:** o valor vem da [ExchangeRate-API](https://www.exchangerate-api.com).
- **Widgets com `{dato}`:** o endereço que você escolher.
- **Logos:** cada página que estiver nos seus atalhos, ou aberta como app no dock, recebe um pedido do logo dela uma vez por mês.
- **Versão nova:** uma vez por dia ele pergunta ao GitHub qual é a última. Não envia nada seu nem instala nada, e pode ser desativado em Configurações > Geral.

A tecla Windows abre o menu do app e as de volume mostram o aviso dele. Para isso ele observa o teclado, mas de cada tecla só vê se é uma dessas: não guarda nem envia o que você digita. Dá para desativar em Configurações > Geral.

Suas configurações, notas e tarefas ficam no seu computador, em `%APPDATA%\RUSTLEEN`. São arquivos de texto sem criptografia, então não guarde senhas ali.

Em [SECURITY.pt-BR.md](SECURITY.pt-BR.md) você vê como o app se protege e como avisar em particular se encontrar uma falha de segurança.

## Situação atual

A 1.0.0 foi a primeira versão pública, e a 1.1.0 trouxe o inglês e o português. A cada mudança o app é testado em três versões do Windows, mas faltam coisas que precisam de um PC com placa de vídeo, som ou bateria: em [docs/PRUEBAS.pt-BR.md](docs/PRUEBAS.pt-BR.md) está o que foi verificado e o que não foi. Se algo não funcionar para você, [conte o que aconteceu](https://github.com/Peepklas/rustleen/issues/new/choose).

## Colaborar

Erros, ideias e mudanças são bem-vindos. Em [CONTRIBUTING.pt-BR.md](CONTRIBUTING.pt-BR.md) está como enviá-los, e em [docs/CODIGO.pt-BR.md](docs/CODIGO.pt-BR.md), como o programa está organizado.

Para compilar você precisa do [Rust](https://rustup.rs) 1.88 ou posterior, no Windows:

```
cargo build --release
```

O programa fica em `target\release\rustleen.exe`. Se você mudar o nome dele para `Instalar-RUSTLEEN.exe`, ele funciona como instalador.

## Licença

Copyright © 2026 Peepklas.

O RUSTLEEN é software livre. Você pode usar, copiar, modificar e compartilhar o app conforme a [Licença Pública Geral GNU](LICENSE) (GPL), versão 3 ou qualquer posterior. Se você distribuir o app, com ou sem mudanças, precisa:

- manter os avisos de autoria e esta mesma licença;
- entregar também o código completo, com as suas mudanças;
- dizer que você o modificou, e quando.

Ele é entregue sem nenhuma garantia.

Além disso, pelas [condições adicionais](AVISO.pt-BR.md#condições-adicionais), uma versão modificada precisa ter outro nome e outro ícone, e dizer que vem do RUSTLEEN. Assim ninguém a confunde com esta.

As partes que vêm de outros projetos estão em [LICENCIAS-DE-TERCEROS.md](LICENCIAS-DE-TERCEROS.md).

O RUSTLEEN é um projeto independente. Não tem relação com o Seelen UI, a Rust Foundation, a Microsoft, o Wallpaper Engine nem o Spotify. Esses nomes pertencem aos seus donos e aqui servem só para dizer com o que o app funciona.
