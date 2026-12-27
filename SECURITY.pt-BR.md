# Segurança

[English](SECURITY.md) · [Español](SECURITY.es.md) · **Português**

## Avisar de uma falha

Se você encontrar algo que permita danificar um computador ou ler dados de outra pessoa, não publique nas issues. Avise em particular usando [este formulário](https://github.com/Peepklas/rustleen/security/advisories/new) e conte:

- qual versão você usa (aparece no final da página Geral);
- como reproduzir o problema, passo a passo;
- o que alguém poderia conseguir com isso.

Os erros comuns vão nas [issues](https://github.com/Peepklas/rustleen/issues/new/choose).

Este é um projeto de uma pessoa só, então não há prazo garantido para resposta. As correções saem na versão mais recente: as anteriores não são corrigidas.

## O que o app lê

Para funcionar, ele vê quais janelas estão abertas e os títulos delas, o que está tocando, o volume, a bateria, a rede e quanto de processador, memória e disco está em uso. Nada disso sai do seu computador.

Ele não lê o que você digita em outros programas. Também não tem contas, publicidade nem estatísticas de uso. Na [seção Privacidade](README.pt-BR.md#privacidade) está tudo o que ele pede à internet.

## Como se protege

- **Sem permissões especiais.** Não pede para ser administrador. O programa e as configurações dele ficam só na conta de quem o instala, e são apagados quando o app é removido.
- **Internet.** Cada pedido tem um limite de tempo e de tamanho. O app não entrega suas credenciais do Windows a nenhuma página, e não obedece a uma página pública que tente enviá-lo a um aparelho da sua rede.
- **Imagens.** Os desenhos SVG são lidos por um leitor próprio, que não executa programas nem abre arquivos de fora. Imagens grandes demais são recusadas antes de serem abertas.
- **Configurações de outras pessoas.** Antes de carregar uma, o app diz a quais páginas os widgets dela vão se conectar. Se não foi você que a salvou, ela é carregada sem atalhos para programas, arquivos ou aparelhos da sua rede.
- **Bibliotecas.** O programa carrega as do Windows somente da pasta do próprio Windows, para que ninguém consiga colocar uma falsa ao lado dele.
- **Dependências.** O único código de terceiros dentro do programa é a biblioteca padrão do Rust e as bibliotecas da Microsoft para conversar com o Windows. Toda semana, e sempre que elas mudam, há uma verificação para saber se alguma tem falha conhecida.
- **Downloads.** O GitHub monta cada versão a partir deste código e deixa um atestado assinado. No [README](README.pt-BR.md#conferir-o-download) está como conferir.

## O que não está coberto

- As configurações, as notas e as tarefas são salvas como texto sem criptografia. Qualquer programa que você use na sua conta pode lê-las: não guarde senhas ali.
- O app ainda não tem assinatura digital, por isso o Windows não consegue dizer quem o fez.
- Um widget com `{dato}` se conecta ao endereço que você escolher. Essa página pode ver o seu endereço de internet, como qualquer página que você visita.
