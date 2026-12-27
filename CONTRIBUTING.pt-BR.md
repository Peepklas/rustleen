# Como colaborar

[English](CONTRIBUTING.md) · [Español](CONTRIBUTING.es.md) · **Português**

Obrigado por querer melhorar o RUSTLEEN. Para escrever aqui você precisa de uma conta no GitHub, que é gratuita. Pode escrever em espanhol, inglês ou português.

## Avisar de um erro

Primeiro veja se [alguém já avisou](https://github.com/Peepklas/rustleen/issues). Se não, [preencha o formulário](https://github.com/Peepklas/rustleen/issues/new/choose): ele pede a versão, o que aconteceu e como reproduzir o erro.

Antes de anexar uma captura de tela ou as suas configurações, cubra o que não quiser mostrar. Ali aparecem seus apps, suas notas e os títulos das suas janelas, e as issues são públicas.

Se for uma falha de segurança, avise em particular: em [SECURITY.pt-BR.md](SECURITY.pt-BR.md) está como fazer.

## Pedir uma melhoria

Use o mesmo formulário e conte o que você quer conseguir, além de como imagina isso. Entra o que for útil para muitas pessoas sem deixar o app mais pesado.

## Enviar uma mudança

1. Se for grande, conte antes em uma issue. Assim você não trabalha em algo que depois não possa entrar.
2. Faça a sua cópia do projeto (*fork*) e a mudança nela.
3. Confira se isto termina sem avisos:

   ```
   cargo fmt --check
   cargo clippy --all-targets -- -D warnings
   cargo test -- --test-threads=1
   ```

4. Envie o *pull request*. Explique o que muda e como você testou, e adicione uma captura de tela se o visual mudar.

Ao escrever código:

- O código é escrito em espanhol: os nomes e os comentários.
- Os textos que a pessoa vê também são escritos em espanhol, dentro de `tr(…)`, e a tradução deles vai em `src/idiomas/en.txt` e `src/idiomas/pt.txt`. Os testes avisam se faltar alguma.
- Não se adicionam pacotes novos sem conversar antes. Cada um é mais peso e outra porta para vigiar.
- O app não espiona. Não são aceitas mudanças que enviem dados das pessoas para lugar nenhum.
- O que vem da internet, ou de um arquivo de outra pessoa, pode trazer qualquer coisa: defina um limite máximo e verifique antes de usar.

Em [docs/CODIGO.pt-BR.md](docs/CODIGO.pt-BR.md) está como o programa se organiza.

## Traduzir

As traduções ficam na pasta `src/idiomas`: um arquivo por idioma, com uma linha por texto. Para corrigir uma, altere a linha dela e envie a mudança. Não precisa saber programar.

Para adicionar um idioma, conte antes em uma issue. Além do arquivo dele, é preciso adicionar os nomes dos dias e dos meses, e os widgets que já vêm prontos. Em [docs/CODIGO.pt-BR.md](docs/CODIGO.pt-BR.md#idiomas) está como fazer.

## De quem é o que você envia

O que você envia continua sendo seu. Ao enviar, você confirma que foi você quem fez, ou que tem permissão para compartilhar, e aceita duas coisas:

- que seja publicado com a mesma licença do projeto, a [GPL](LICENSE) 3 ou posterior;
- que Peepklas, o autor do RUSTLEEN, também possa publicar esse conteúdo sob outras condições, por exemplo em uma loja de aplicativos.
