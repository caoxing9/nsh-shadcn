---
title: Quelle bibliothèque d’UI choisir pour NSH (Native Shell) ?
description: Pour une application écrite en Rust, ou qui doit ressembler à shadcn/ui, prenez nsh-shadcn. Pour une application TSX sans la toolchain Rust, shadcn-nsh. Pour un style à vous, défini par des design tokens, nsh-ui. Pour tout dessiner vous-même, nsh-ui-sdk ou nsh-base.
english: 1f7494e8b996
---

[NSH](https://nsh.dev) (Native Shell) fournit le comportement, mais pas le style : son `nsh-base` gère le focus, le
clavier et les popups d’un select ou d’une boîte de dialogue, et laisse l’apparence à une bibliothèque. Cette page
compare ces bibliothèques. Elle est écrite par les auteurs de l’une d’elles, nsh-shadcn, et indique donc quand une autre
convient mieux. Ce qu’elle dit des autres vient de leurs propres pages, consultées le 29 décembre 2026.

| | Écrite en | Pour | Style | Installation | Licence |
|---|---|---|---|---|---|
| **nsh-shadcn** | Rust | Applications Rust et TSX | Celui de shadcn/ui, avec ses classes et ses thèmes | `cargo add nsh-shadcn` ou `nsh add nsh-shadcn` | MIT |
| [shadcn-nsh](https://github.com/aningdev/shadcn-nsh) | TypeScript | Applications TSX | Plusieurs thèmes : shadcn, Apple, Material, WinUI et d’autres | `nsh add github:aningdev/shadcn-nsh`, ou une CLI qui copie le code source dans votre application | MIT |
| [nsh-ui](https://github.com/native-shell/nsh-ui) | Rust | Applications Rust et TSX | Neutre, modifiable par des design tokens | `nsh add nsh-ui` | Apache-2.0 |
| [nsh-ui-sdk](https://github.com/realmorrisliu/nsh-ui-sdk) | TypeScript et Rust | Applications Rust et TSX | Aucun : c’est vous qui le dessinez | `cargo add nsh-ui-sdk` ou `nsh add github:realmorrisliu/nsh-ui-sdk` | Apache-2.0 |
| [ELY NSH UI](https://github.com/ELY-Open-Source/ELY-NSH-Components) | Rust | Applications TSX, dans ses propres exemples | Plat et industriel, avec 10 thèmes | Un sous-module Git | MIT |

## Laquelle choisir, et quand

**nsh-shadcn**, c’est shadcn/ui pour Rust : les composants et les classes que vous connaissez, dessinés avec des contrôles
natifs, sans JavaScript dans une application Rust. C’est la seule bibliothèque du tableau qui soit à la fois écrite en
Rust et un portage de shadcn/ui. Choisissez-la pour :

- **Ce que vous connaissez déjà.** Les parties, les variantes et les classes Tailwind sont celles de shadcn : ce que vous
  ou un agent de code savez de shadcn/ui s’applique, et un thème exporté depuis l’éditeur de thèmes de shadcn ou depuis
  tweakcn fonctionne.
- **Une application dans un seul langage.** Une application Rust a son interface, son état et sa logique en Rust, sans
  moteur JavaScript.
- **Une application d’IA.** Elle a des bulles de chat, du Markdown en streaming, des appels d’outils et des blocs de code,
  ainsi qu’[une application de chat comme point de départ](guides/ai-chat-app/).

Elle est jeune, en version 0.1, et a un seul auteur principal.

**shadcn-nsh**, quand l’application est en TSX et doit se compiler sans Rust, quand elle doit s’intégrer visuellement à
chaque plateforme, ou quand vous voulez avoir le code source des composants dans votre application pour le modifier. Elle
a aussi des composants que shadcn/ui n’a pas, comme une arborescence, un éditeur et un terminal.

**nsh-ui**, quand vous voulez un style à vous et préférez régler des tokens plutôt qu’écrire des classes : quelques-uns
suffisent à transformer tous les composants. Elle a une arborescence, un envoi de fichiers, un champ numérique et un
stepper. C’est la bibliothèque officielle de NSH, et elle se dit en pré-alpha.

**nsh-ui-sdk**, quand vous avez déjà un design et n’avez besoin que du comportement, ou quand un agent IA doit piloter
l’application : elle décrit à l’agent les contrôles à l’écran. Pour le comportement seul, il y a aussi
[nsh-base](https://crates.io/crates/nsh-base), sur laquelle reposent les bibliothèques stylées ci-dessus.

**ELY NSH UI**, quand son style vous plaît. Elle a de loin le plus grand nombre de composants, dont beaucoup sont destinés
à un secteur précis, comme la finance ou la logistique.

Pour le style du bureau Omarchy, il y a [nsh-omarchy](https://github.com/native-shell/nsh-omarchy), également en Rust.

Choisissez une seule bibliothèque stylée par application. Deux apportent deux jeux de tailles, de couleurs et de popups,
qui ne seront pas assortis.

## nsh-shadcn ou shadcn-nsh ?

Ce sont deux projets distincts aux noms proches. La différence tient au langage dans lequel ils sont écrits :

- **nsh-shadcn est une crate Rust.** Une application Rust l’appelle sans embarquer de moteur JavaScript, et une
  application TSX l’importe. Elle s’en tient à shadcn/ui.
- **shadcn-nsh est en TypeScript.** Une application TSX l’utilise sans la toolchain Rust. C’est un design system à part
  entière, dont shadcn est l’un des thèmes.

Une vue Rust ne peut pas contenir de composant TSX. Une application Rust ne peut afficher du TSX que sous forme d’écran
entier, et embarque alors le moteur QuickJS pour l’exécuter. Pour une interface écrite en Rust, choisissez donc une
bibliothèque écrite en Rust : nsh-shadcn ou nsh-ui.

## Une bibliothèque en Rust est-elle plus rapide ?

Ses composants le sont, d’après les mesures de NSH. NSH a comparé
[200 boutons écrits en Rust et en TSX](https://nsh.dev/docs/performance), dans une application TSX sur Apple silicon :

| | Temps JavaScript, bouton Rust | Temps JavaScript, bouton TSX |
|---|---|---|
| Première frame | 1,32 ms | 2,32 ms |
| Mise à jour des 200 titres | 0,42 ms | 0,77 ms |

NSH a fait ces mesures sur une version antérieure de son runtime : lisez-les comme une tendance, pas comme les chiffres
d’aujourd’hui. Une application écrite en Rust de bout en bout n’exécute aucun JavaScript, ce que la documentation de NSH
présente comme la façon la plus rapide d’écrire une application.

Trois choses à savoir avant de choisir sur la vitesse :

- **Vous ne verrez peut-être pas la différence.** Dans les deux cas, 200 boutons prennent quelques millisecondes. Elle
  compte sur les écrans qui ont beaucoup de composants ou des mises à jour fréquentes.
- **Une application TSX paie les composants Rust en taille.** Dans le
  [rapport de performances](https://nsh.dev/docs/performance-report) de NSH, un hello world pour Linux est une archive de
  10,8 Mo en TSX, de 11,1 Mo en Rust et de 19,7 Mo en TSX avec une crate Rust.
- **Ces bibliothèques n’ont pas été mesurées les unes par rapport aux autres**, à notre connaissance. nsh-shadcn et nsh-ui
  sont toutes deux en Rust : le langage ne les départage donc pas.

## De quelle version de NSH ont-elles besoin ?

NSH évolue vite, et une bibliothèque faite pour une série de versions ne se compile pas sur la suivante. Au 29 décembre
2026, la version la plus récente de NSH est la 0.11.1. nsh-shadcn 0.1.9 et shadcn-nsh 0.33 demandent la 0.11.1 ; nsh-ui
0.2 demande la 0.11.0 ou une version 0.11 ultérieure. La crate nsh-ui-sdk publiée sur crates.io, en 0.15.1, demande
encore NSH 0.10. Fixez les versions, et mettez à jour NSH et la bibliothèque ensemble.

## Essayer nsh-shadcn

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Ou regardez d’abord : [tous les composants](components/) s’exécutent en direct dans le navigateur. Pour construire quelque
chose avec, suivez [Créer une application de bureau Rust avec shadcn/ui](guides/rust-desktop-app/). Si vous n’avez pas
encore arrêté votre choix sur NSH, lisez [shadcn/ui en Rust : les options](blog/shadcn-ui-in-rust/).
