# Como o código está organizado

[English](CODIGO.en.md) · [Español](CODIGO.md) · **Português**

| Arquivo | O que faz |
| --- | --- |
| `main.rs` | Janelas e mensagens do Windows |
| `app.rs` | Junta tudo e decide quando mostrar cada coisa |
| `superficie.rs` | Aparecer e se esconder em uma borda da tela |
| `barra.rs`, `modulos.rs`, `dock.rs`, `panel.rs`, `menus.rs` | A barra, o dock e os menus deles |
| `panel_ajustes.rs`, `ui.rs`, `editor.rs`, `campo.rs` | A janela de configurações, os controles dela e o editor de widgets |
| `ajustes.rs`, `estilos.rs`, `historial.rs` | As configurações, os estilos prontos e o desfazer |
| `widgets.rs`, `galeria.txt` | O que é um widget, e os que já vêm prontos |
| `mesa.rs`, `pintar_widget.rs`, `escribir.rs` | Os widgets na área de trabalho |
| `datos.rs`, `clima.rs`, `fuentes.rs`, `espectro.rs` | O que os widgets mostram |
| `musica.rs`, `portada.rs` | O que está tocando, e a capa |
| `fondos.rs`, `motor.rs`, `gpu.rs`, `video.rs`, `fondos.hlsl`, `escritorio.rs` | O motor dos papéis de parede |
| `wallpaper_engine.rs` | A conexão com o Wallpaper Engine |
| `apps.rs`, `procesos.rs`, `iconos.rs`, `logos.rs`, `ventana_activa.rs` | Apps abertos, os nomes e as imagens deles |
| `ayudante.rs` | A thread que descobre o que está aberto, sem parar a barra |
| `archivos.rs`, `caidas.rs` | Salvar sem perder nada, e abrir de novo se cair |
| `memoria.rs`, `audio.rs`, `bateria.rs`, `red.rs`, `reloj.rs` | Leituras do sistema |
| `lienzo.rs`, `texto.rs`, `trazos.rs`, `tema.rs`, `imagenes.rs`, `svg.rs`, `vistas.rs` | Desenho, fontes, ícones, cores e imagens |
| `internet.rs`, `json.rs`, `etiquetas.rs` | Pedir uma página, e ler JSON, HTML e SVG |
| `instalador.rs` | Instalar, atualizar, remover e iniciar com o Windows |
| `idioma.rs`, `idiomas/` | Os textos em inglês e em português, e os widgets prontos nesses idiomas |

## Ideias principais

- **Nada é desenhado se não mudou.** A barra, o dock e os widgets usam a CPU, e só quando muda algo do que eles mostram.
- **O que pode demorar vai em outra thread.** É nela que se consultam outros programas e a internet, para que um que esteja travado não pare a barra.
- **Os papéis de parede animados vão em outro processo.** Ele só abre se você puser um, e usa a placa de vídeo.
- **As configurações são texto.** O que falta ou não se entende assume o valor original, e uma versão nova sabe ler as configurações de uma antiga.

## Idiomas

No código, os textos são escritos em espanhol. Os que aparecem na tela passam por `tr("…")`, que os troca pelo texto do idioma escolhido. Os que têm dados dentro passam por `tr_con("Cerrar las {n} ventanas", …)`, porque em outro idioma os dados podem vir em outra ordem.

As traduções estão em `src/idiomas/en.txt` e `src/idiomas/pt.txt`, com uma linha por texto: o texto em espanhol, ` = ` e a tradução. O que não estiver ali aparece em espanhol.

- **Adicionar um texto:** escreva em espanhol dentro de `tr` e adicione aos dois arquivos. Os testes falham se faltar em algum, e também se sobrar um que ninguém usa mais.
- **Duas traduções para o mesmo texto:** elas se diferenciam por uma marca entre colchetes no final, como em `tr("Fondo [del widget]")`. A marca nunca aparece.
- **O que não passa por `tr`:** os nomes dos dias e dos meses, que estão em `reloj.rs`, e os widgets que vêm prontos, que têm um arquivo por idioma (`galeria.txt` e os de `src/idiomas`).
- **Adicionar um idioma:** ele entra em `Idioma`, no `idioma.rs`, com o seu arquivo de textos; nos nomes de `reloj.rs`; na galeria de `widgets.rs`, com o arquivo dele, e na opção `Op::Idioma` de `ajustes.rs`.

O que é salvo não depende do idioma: as configurações e os widgets usam sempre as mesmas chaves, como `fecha = corta` ou `{hora}`.

## Compilar

No Windows, com [Rust](https://rustup.rs) 1.88 ou posterior e as ferramentas de C++ do Visual Studio:

```
cargo build --release
```

Em `.cargo/config.toml` estão as proteções do programa final, com a explicação de cada uma.

A opção `--features demo` é só para testes: ela finge o volume, a bateria, o clima, a música e o idioma do Windows em um computador que não os tem. As versões publicadas não a incluem.

## Testar

```
cargo test -- --test-threads=1
```

Os testes rodam um de cada vez porque alguns usam o mesmo arquivo ou a mesma parte do Windows.

A cada mudança, o GitHub roda esses testes e depois usa o app em três versões do Windows, com `pruebas/en_windows.ps1`: instala, tira capturas de tela, atualiza e remove. As capturas ficam no final da página de cada [verificação](https://github.com/Peepklas/rustleen/actions/workflows/revisar.yml).

O que foi testado à mão, e o que falta, está em [PRUEBAS.pt-BR.md](PRUEBAS.pt-BR.md).

## A página

A pasta `web` é [a página do projeto](https://peepklas.github.io/rustleen/pt/). Cada mudança que chega à branch principal é publicada automaticamente. A página não usa bibliotecas nem precisa ser compilada.

Ela tem um arquivo por idioma: `web/index.html` em espanhol, `web/en/index.html` e `web/pt/index.html`. Os textos que o `pagina.js` escreve estão no começo desse arquivo, e as imagens com texto têm uma cópia em `web/imagenes/en` e `web/imagenes/pt`. Quando um texto muda, mude nos três idiomas.

Os papéis de parede são os do app: a página lê `src/fondos.hlsl` e o converte para WebGL. Para vê-la no seu computador, copie esse arquivo para `web` e abra a pasta com um servidor, por exemplo `python -m http.server -d web`.

## Publicar uma versão

1. Mude o número em `Cargo.toml`, `recursos/app.rc`, `recursos/app.manifest` e nas três páginas de `web`. Um teste avisa se algum ficar diferente.
2. Escreva o que mudou em `NOVEDADES.md` e nas versões dele em inglês e em português.
3. Na aba Actions do GitHub, entre em **Publicar** e clique em **Run workflow**. O GitHub testa o código, monta o instalador e publica a versão.
