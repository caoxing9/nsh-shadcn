---
title: shadcn/ui en Rust : les options
description: Comment donner à une application Rust le style de shadcn/ui : nsh-shadcn, GPUI Kit, Dioxus components, ou l’original dans Tauri. Avec quoi chacun dessine, où il tourne et quand le choisir.
english: f12c0c0cd40c
---

shadcn/ui, ce sont des composants React pour le navigateur. Une application Rust qui doit lui ressembler a quatre grandes
options. Cette page est écrite par les auteurs de l’une d’elles, nsh-shadcn, et indique donc quand une autre convient
mieux. Ce qu’elle dit des autres vient de leurs propres pages, consultées en décembre 2026.

| | Dessine avec | Tourne sur | Vous écrivez | shadcn/ui |
|---|---|---|---|---|
| **nsh-shadcn** sur [NSH](https://github.com/longbridge/nsh) | Vues natives : AppKit, UIKit, Android, Win32, GTK 4 ; HTML sur le web | macOS, Windows, Linux, iOS, Android, web | Rust ou TSX | Un portage : les classes, parties, props et thèmes de shadcn |
| [GPUI Kit](https://github.com/longbridge/gpui-component) (gpui-component) | GPUI, sur le GPU | macOS, Windows, Linux, WebAssembly | Rust | « UI design based on shadcn/ui » |
| [Dioxus components](https://github.com/DioxusLabs/components) | Une web view ; WGPU ou Freya à titre expérimental | Web, macOS, Windows, Linux, iOS, Android | Rust (`rsx!`) | « a shadcn style component library » |
| [Tauri](https://github.com/tauri-apps/tauri) avec shadcn/ui lui-même | La web view du système | Windows, macOS, Linux, iOS, Android | TypeScript pour l’UI, Rust derrière | L’original |

## Laquelle choisir, et quand

**nsh-shadcn**, quand l’application doit avoir des vues natives et le style de shadcn, sur ordinateur et sur téléphone, ou
quand l’équipe (ou son agent de code) connaît shadcn/ui : les chaînes de classes et les parties sont les mêmes. Elle est
jeune, en version 0.1, et NSH aussi : attendez-vous à des changements d’une version à l’autre.

**GPUI Kit**, pour une application de bureau qui dessine beaucoup, comme un éditeur ou un écran de trading. GPUI dessine
lui-même chaque pixel : l’application a donc la même apparence partout et n’utilise pas les contrôles de la plateforme.

**Dioxus**, quand l’application est surtout un site web, ou quand vous voulez le modèle de React en Rust, avec du HTML et
du CSS en dessous.

**Tauri**, quand vous avez déjà une application React avec shadcn/ui, ou besoin d’une bibliothèque web sans équivalent en
Rust. Vous avez le vrai shadcn/ui, et une web view avec.

## Sans le style de shadcn

[egui](https://github.com/emilk/egui), [iced](https://github.com/iced-rs/iced) et [Slint](https://github.com/slint-ui/slint)
sont des bibliothèques d’interface graphique Rust bien établies, chacune avec son propre style. Choisissez l’une d’elles si
shadcn/ui n’est pas une exigence : egui pour des outils et des panneaux de débogage, iced pour une application dans le
style d’Elm, Slint pour une UI décrite dans son propre langage de balisage, y compris sur des appareils embarqués.

Pour Leptos et Yew, il existait un [portage de shadcn/ui](https://github.com/RustForWeb/shadcn-ui) ; son dépôt a été
archivé en février 2026.

## À quel point nsh-shadcn est-elle fidèle ?

Chaque composant est affiché à côté du balisage de shadcn dans un navigateur, en clair et en sombre, puis comparé. Là où
NSH ne peut pas faire ce que fait CSS, la page du composant indique la différence sous « Différences avec NSH ». Ce qui
manque : `form`, qui est une surcouche de react-hook-form.

## Essayer

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Ou regardez d’abord : [tous les composants](components/) s’exécutent en direct dans le navigateur. Pour construire quelque
chose avec, suivez [Créer une application de bureau Rust avec shadcn/ui](guides/rust-desktop-app/).
