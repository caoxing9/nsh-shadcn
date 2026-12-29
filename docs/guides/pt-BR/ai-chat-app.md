---
title: Crie um app nativo de chat com IA
description: Um cliente de chat para desktop e celular com os componentes de chat do shadcn/ui: respostas em streaming como Markdown, raciocínio, chamadas de ferramentas, perguntas ao usuário e qualquer servidor com a API de chat da OpenAI.
english: 9caada6e1fc4
---

Este guia parte de um app de chat que já funciona e mostra onde mudá-lo: o modelo com que ele conversa, as ferramentas
que o modelo pode chamar e como uma resposta é desenhada. O app é em TSX, sobre o [NSH](https://nsh.dev); os componentes
são views nativas de uma crate em Rust.

Você precisa do [Rust](https://rustup.rs) e da [CLI do NSH](https://nsh.dev/docs/installation).

## Inicie o app

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

Ele responde com um modelo de demonstração que não precisa de rede, então dá para experimentar tudo de uma vez: uma
resposta em streaming, o raciocínio do modelo, uma chamada de ferramenta e uma pergunta que ele faz a você.

## Conecte um modelo

Abra as configurações no app e escolha um servidor com a API de chat da OpenAI. Para o [Ollama](https://ollama.com) na
mesma máquina, o endereço é `http://localhost:11434/v1`. A chave fica só na memória: ela some quando o app é fechado.
Para guardá-la, use o lugar em que a sua plataforma armazena segredos, não as configurações do app.

Um modelo é um objeto cujo `reply` produz trechos de texto, de raciocínio e de chamadas de ferramentas. Um modelo com
outra API é um arquivo em `model/` que segue o tipo `Model`, de `model/types.ts`:

```tsx
{{ templates/chat/model/types.ts }}
```

## Dê uma ferramenta ao modelo

`model/tools.ts` contém o que o modelo pode chamar: a descrição de cada ferramenta, os parâmetros dela como um JSON
Schema e a função que a executa. O app tem duas, `current_time` e `ask_user`. A segunda não executa nada: o app desenha
as perguntas com o [Questionnaire](components/questionnaire/) e devolve ao modelo as respostas do usuário.

Uma ferramenta que altera algo, como um arquivo, deve perguntar ao usuário antes. O texto que um modelo lê pode
convencê-lo a fazer uma chamada.

## Desenhe a resposta

Uma resposta é uma lista de partes, e cada uma tem o seu componente:

| Parte | Componente |
|---|---|
| Texto | [Markdown](components/markdown/): `streaming` enquanto é escrito |
| Raciocínio e chamadas de ferramentas | [Trace](components/trace/): uma linha que se abre |
| Uma pergunta | [Questionnaire](components/questionnaire/) |
| Código no texto | O visual do [Code Block](components/code-block/), dentro do Markdown |

```tsx
<Markdown
  text={props.part.text}
  streaming={props.streaming}
  size="sm"
  onLinkPress={(e) => open(e.url)}
/>
```

Um link em uma resposta é texto do modelo, não seu: o app só abre endereços `http` e `https`.

A lista em si é um [Message Scroller](components/message-scroller/): ela acompanha a resposta enquanto cresce e para de
acompanhar quando o leitor rola para cima.

## Teste o app

`tests/app.test.tsx` roda o app inteiro com o modelo de demonstração: uma resposta em streaming, Stop, uma pergunta
respondida, uma conversa excluída. `nsh test` não precisa de rede nem de chave.

## Em Rust

Os componentes são os mesmos em Rust (`ui::markdown(..)`, `ui::trace()`, `ui::use_questionnaire()`). O app é em TSX por
um motivo: no NSH 0.11, `fetch` em Rust entrega o corpo inteiro, e só em TSX entrega uma resposta aos poucos. Um app em
Rust pode fazer streaming com um cliente HTTP próprio.

## Próximos passos

- [Todos os componentes](components/), rodando ao vivo
- [Um app desktop em Rust](guides/rust-desktop-app/)
