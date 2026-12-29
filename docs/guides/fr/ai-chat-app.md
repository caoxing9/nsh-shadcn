---
title: Créer une application de chat IA native
description: Un client de chat pour ordinateur et mobile, basé sur les composants de chat de shadcn/ui : réponses en streaming rendues en Markdown, réflexions, appels d’outils, questions à l’utilisateur, tout serveur doté de l’API chat d’OpenAI.
english: 9caada6e1fc4
---

Ce guide part d’une application de chat qui fonctionne et montre où la modifier : le modèle auquel elle parle, les outils
que le modèle peut appeler et l’affichage des réponses. L’application est écrite en TSX sur [NSH](https://nsh.dev) ; ses
composants sont des vues natives fournies par une crate Rust.

Il vous faut [Rust](https://rustup.rs) et la [CLI de NSH](https://nsh.dev/docs/installation).

## Démarrer l’application

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

Elle répond à l’aide d’un modèle de démonstration qui n’a pas besoin du réseau, ce qui permet de tout essayer d’emblée :
une réponse en streaming, les réflexions du modèle, un appel d’outil et une question qu’il vous pose.

## Connecter un modèle

Ouvrez les réglages de l’application et choisissez un serveur doté de l’API chat d’OpenAI. Pour
[Ollama](https://ollama.com) sur la même machine, l’adresse est `http://localhost:11434/v1`. La clé reste uniquement en
mémoire : elle disparaît à la fermeture de l’application. Pour la conserver, enregistrez-la là où votre plateforme range
les secrets, pas dans les réglages de l’application.

Un modèle est un objet dont `reply` produit des fragments de texte, des réflexions et des appels d’outils. Pour un modèle
doté d’une autre API, créez dans `model/` un fichier qui respecte `Model`, défini dans `model/types.ts` :

```tsx
{{ templates/chat/model/types.ts }}
```

## Donner un outil au modèle

`model/tools.ts` contient ce que le modèle peut appeler : la description de chaque outil, ses paramètres sous forme de
JSON Schema et la fonction qui l’exécute. L’application en a deux, `current_time` et `ask_user`. Le second n’exécute
rien : l’application affiche ses questions avec [Questionnaire](components/questionnaire/) et renvoie au modèle les
réponses de l’utilisateur.

Un outil qui modifie quelque chose, un fichier par exemple, devrait d’abord demander l’accord de l’utilisateur. Le texte
que lit un modèle peut l’amener à faire un appel.

## Afficher la réponse

Une réponse est une liste de parties, et chacune a son composant :

| Partie | Composant |
|---|---|
| Texte | [Markdown](components/markdown/) : `streaming` pendant l’écriture |
| Réflexions et appels d’outils | [Trace](components/trace/) : une ligne qui se déplie |
| Une question | [Questionnaire](components/questionnaire/) |
| Code dans le texte | Le style de [Code Block](components/code-block/), dans Markdown |

```tsx
<Markdown
  text={props.part.text}
  streaming={props.streaming}
  size="sm"
  onLinkPress={(e) => open(e.url)}
/>
```

Un lien dans une réponse est un texte du modèle, pas le vôtre : l’application n’ouvre que les adresses `http` et `https`.

La liste elle-même est un [Message Scroller](components/message-scroller/) : elle suit la réponse à mesure qu’elle
s’allonge, et cesse de la suivre quand le lecteur remonte.

## La tester

`tests/app.test.tsx` exécute toute l’application avec le modèle de démonstration : une réponse en streaming, Stop, une
question à laquelle on répond, une conversation supprimée. `nsh test` n’a besoin ni de réseau ni de clé.

## En Rust

Les composants sont les mêmes depuis Rust (`ui::markdown(..)`, `ui::trace()`, `ui::use_questionnaire()`). L’application
est en TSX pour une seule raison : dans NSH 0.11, `fetch` en Rust renvoie le corps entier, et seul TSX permet de recevoir
une réponse morceau par morceau. Une application Rust peut faire du streaming avec son propre client HTTP.

## Et ensuite

- [Tous les composants](components/), exécutés en direct
- [Une application de bureau en Rust](guides/rust-desktop-app/)
