---
title: Qual biblioteca de UI usar com o NSH (Native Shell)?
description: Para um app escrito em Rust, ou que deva ter o visual do shadcn/ui, use o nsh-shadcn. Para um app em TSX sem a toolchain do Rust, use o shadcn-nsh. Para um visual próprio feito com design tokens, use o nsh-ui. Para desenhar tudo você mesmo, use o nsh-ui-sdk ou o nsh-base.
english: 1f7494e8b996
---

O [NSH](https://nsh.dev) (Native Shell) traz comportamento, mas não um visual: o `nsh-base` cuida do foco, do teclado e
dos popups de um select ou de um diálogo e deixa o estilo para uma biblioteca. Esta página compara essas bibliotecas. Ela
foi escrita pelos autores de uma delas, o nsh-shadcn, e por isso diz quando outra é mais adequada. O que ela diz sobre as
outras vem das páginas delas, lidas em 29 de dezembro de 2026.

| | Escrita em | Para | Visual | Instalação | Licença |
|---|---|---|---|---|---|
| **nsh-shadcn** | Rust | Apps em Rust e TSX | O do shadcn/ui, com as próprias classes e temas dele | `cargo add nsh-shadcn` ou `nsh add nsh-shadcn` | MIT |
| [shadcn-nsh](https://github.com/aningdev/shadcn-nsh) | TypeScript | Apps em TSX | Vários temas: shadcn, Apple, Material, WinUI e mais | `nsh add github:aningdev/shadcn-nsh`, ou uma CLI que copia o código-fonte para o seu app | MIT |
| [nsh-ui](https://github.com/native-shell/nsh-ui) | Rust | Apps em Rust e TSX | Neutro, alterado por design tokens | `nsh add nsh-ui` | Apache-2.0 |
| [nsh-ui-sdk](https://github.com/realmorrisliu/nsh-ui-sdk) | TypeScript e Rust | Apps em Rust e TSX | Nenhum: você desenha | `cargo add nsh-ui-sdk` ou `nsh add github:realmorrisliu/nsh-ui-sdk` | Apache-2.0 |
| [ELY NSH UI](https://github.com/ELY-Open-Source/ELY-NSH-Components) | Rust | Apps em TSX, nos próprios exemplos | Plano e industrial, com 10 temas | Um submódulo do Git | MIT |

## Quando escolher cada uma

**nsh-shadcn** é o shadcn/ui para Rust: os componentes e as classes que você conhece, desenhados com controles nativos,
sem JavaScript em um app em Rust. É a única biblioteca da tabela que é, ao mesmo tempo, escrita em Rust e um port do
shadcn/ui. Escolha-a por estes motivos:

- **O que você já sabe.** As partes, as variantes e as classes Tailwind são as do shadcn. Assim, o que você ou um agente
  de código sabe sobre o shadcn/ui continua valendo, e um tema exportado do editor de temas do shadcn ou do tweakcn
  funciona.
- **Um app em uma só linguagem.** Um app em Rust tem a interface, o estado e a lógica em Rust, e nenhum motor de
  JavaScript.
- **Um app de IA.** Ela tem balões de chat, Markdown em streaming, chamadas de ferramentas e blocos de código, além de
  [um app de chat como ponto de partida](guides/ai-chat-app/).

É uma biblioteca jovem, na versão 0.1, e tem um autor principal.

**shadcn-nsh**, quando o app é em TSX e deve ser compilado sem Rust, quando deve ter um visual natural em cada plataforma ou
quando você quer o código-fonte dos componentes no seu app para editar. Ela também tem componentes que o shadcn/ui não
tem, como uma árvore, um editor e um terminal.

**nsh-ui**, quando você quer um visual próprio e prefere definir tokens a escrever classes: alguns deles já remodelam
todos os componentes. Ela tem uma árvore, um upload de arquivos, um campo numérico e um stepper. É a biblioteca oficial
do NSH e se descreve como pre-alpha.

**nsh-ui-sdk**, quando você já tem um design e só precisa do comportamento, ou quando um agente de IA deve operar o app:
ela descreve ao agente os controles que estão na tela. Só para o comportamento, há também o
[nsh-base](https://crates.io/crates/nsh-base), sobre o qual são feitas as bibliotecas com estilo citadas acima.

**ELY NSH UI**, quando você gosta do visual dela. É, de longe, a que tem mais componentes, muitos deles para um setor
específico, como finanças ou logística.

Para o visual do desktop Omarchy, há o [nsh-omarchy](https://github.com/native-shell/nsh-omarchy), também em Rust.

Escolha uma só biblioteca com estilo por app. Duas trazem dois conjuntos de tamanhos, cores e popups, que não vão
combinar.

## nsh-shadcn ou shadcn-nsh?

São projetos separados com nomes parecidos. A diferença está na linguagem em que são escritos:

- **O nsh-shadcn é uma crate em Rust.** Um app em Rust a chama sem nenhum motor de JavaScript no app, e um app em TSX a
  importa. Ela segue o shadcn/ui.
- **O shadcn-nsh é TypeScript.** Um app em TSX o usa sem a toolchain do Rust. É um design system próprio, e o shadcn é um
  dos temas dele.

Uma view em Rust não pode conter um componente em TSX. Um app em Rust só pode mostrar TSX como uma tela inteira e, nesse
caso, leva junto o motor QuickJS para executá-lo. Portanto, para uma interface escrita em Rust, escolha uma biblioteca
escrita em Rust: nsh-shadcn ou nsh-ui.

## Uma biblioteca em Rust é mais rápida?

Os componentes dela são, segundo as medições do próprio NSH. O NSH comparou
[200 botões escritos em Rust e em TSX](https://nsh.dev/docs/performance), em um app em TSX no Apple silicon:

| | Tempo de JavaScript, botão em Rust | Tempo de JavaScript, botão em TSX |
|---|---|---|
| Primeiro frame | 1,32 ms | 2,32 ms |
| Atualização dos 200 títulos | 0,42 ms | 0,77 ms |

O NSH mediu isso em uma versão anterior do runtime, então leia os números como uma tendência, não como os valores de
hoje. Um app escrito em Rust de ponta a ponta não executa nenhum JavaScript; segundo a documentação do NSH,
essa é a forma mais rápida de escrever um app.

Três coisas a saber antes de escolher pela velocidade:

- **Talvez você não perceba.** Nos dois casos, 200 botões levam poucos milissegundos. A diferença conta em telas com
  muitos componentes ou atualizações frequentes.
- **Um app em TSX paga pelos componentes em Rust em tamanho.** No
  [relatório de desempenho](https://nsh.dev/docs/performance-report) do NSH, um hello world para Linux é um arquivo
  compactado de 10,8 MB em TSX, 11,1 MB em Rust e 19,7 MB em TSX com uma crate em Rust.
- **Estas bibliotecas não foram medidas umas contra as outras**, até onde sabemos. O nsh-shadcn e o nsh-ui são ambos em
  Rust, então a linguagem não decide entre os dois.

## De qual versão do NSH elas precisam?

O NSH muda rápido, e uma biblioteca feita para uma linha de versões não compila na seguinte. Em 29 de dezembro de 2026, a
versão mais recente do NSH é a 0.11.1. O nsh-shadcn 0.1.9 e o shadcn-nsh 0.33 precisam da 0.11.1; o nsh-ui 0.2 precisa da
0.11.0 ou de uma versão 0.11 posterior. A crate nsh-ui-sdk no crates.io, na versão 0.15.1, ainda pede o NSH 0.10. Fixe as
versões e atualize o NSH e a biblioteca juntos.

## Experimente o nsh-shadcn

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Ou veja antes: [todos os componentes](components/) rodam ao vivo no navegador. Para construir algo com eles, siga
[Crie um app desktop em Rust com shadcn/ui](guides/rust-desktop-app/). Se você ainda não se decidiu pelo NSH, leia
[shadcn/ui em Rust: as opções](blog/shadcn-ui-in-rust/).
