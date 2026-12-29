---
title: Eine native KI-Chat-App bauen
description: Ein Chat-Client für Desktop und Mobilgeräte mit den Chat-Komponenten von shadcn/ui: Antworten als gestreamtes Markdown, Gedankengänge, Tool-Aufrufe, Fragen an den Benutzer, jeder Server mit der Chat-API von OpenAI.
english: 9caada6e1fc4
---

Diese Anleitung geht von einer funktionierenden Chat-App aus und zeigt, wo Sie sie ändern: das Modell, mit dem sie
spricht, die Tools, die das Modell aufrufen darf, und die Darstellung einer Antwort. Die App ist in TSX auf
[NSH](https://nsh.dev) geschrieben; ihre Komponenten sind native Views aus einem Rust-Crate.

Sie brauchen [Rust](https://rustup.rs) und die [NSH CLI](https://nsh.dev/docs/installation).

## Die App starten

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-chat chat
cd my-chat && nsh run
```

Es antwortet ein Demo-Modell, das kein Netzwerk braucht. So lässt sich alles sofort ausprobieren: eine Antwort, die
gestreamt wird, die Gedankengänge des Modells, ein Tool-Aufruf und eine Frage, die es Ihnen stellt.

## Ein Modell verbinden

Öffnen Sie die Einstellungen der App und wählen Sie einen Server mit der Chat-API von OpenAI. Für
[Ollama](https://ollama.com) auf demselben Rechner lautet die Adresse `http://localhost:11434/v1`. Der Schlüssel bleibt
nur im Arbeitsspeicher: Wenn die App geschlossen wird, ist er weg. Soll er erhalten bleiben, speichern Sie ihn dort, wo
Ihre Plattform Geheimnisse ablegt, nicht in den Einstellungen der App.

Ein Modell ist ein Objekt, dessen `reply` Stücke von Text, Gedankengängen und Tool-Aufrufen liefert. Ein Modell mit einer
anderen API ist eine Datei in `model/`, die sich an `Model` aus `model/types.ts` hält:

```tsx
{{ templates/chat/model/types.ts }}
```

## Dem Modell ein Tool geben

In `model/tools.ts` steht, was das Modell aufrufen darf: zu jedem Tool die Beschreibung, die Parameter als JSON Schema und
die Funktion, die es ausführt. Die App hat zwei, `current_time` und `ask_user`. Das zweite führt nichts aus: Die App
zeichnet seine Fragen mit [Questionnaire](components/questionnaire/) und gibt die Antworten des Benutzers an das Modell
zurück.

Ein Tool, das etwas verändert, zum Beispiel eine Datei, sollte vorher den Benutzer fragen. Ein Modell kann durch den Text,
den es liest, zu einem Aufruf verleitet werden.

## Die Antwort darstellen

Eine Antwort ist eine Liste von Teilen, und jeder Teil hat seine Komponente:

| Teil | Komponente |
|---|---|
| Text | [Markdown](components/markdown/): `streaming`, solange er geschrieben wird |
| Gedankengänge und Tool-Aufrufe | [Trace](components/trace/): eine Zeile, die sich aufklappen lässt |
| Eine Frage | [Questionnaire](components/questionnaire/) |
| Code im Text | Der Look von [Code Block](components/code-block/), innerhalb von Markdown |

```tsx
<Markdown
  text={props.part.text}
  streaming={props.streaming}
  size="sm"
  onLinkPress={(e) => open(e.url)}
/>
```

Ein Link in einer Antwort ist Text des Modells, nicht Ihrer: Die App öffnet nur Adressen mit `http` und `https`.

Die Liste selbst ist ein [Message Scroller](components/message-scroller/): Er folgt der Antwort, während sie wächst, und
hört damit auf, sobald der Leser nach oben scrollt.

## Testen

`tests/app.test.tsx` führt die ganze App mit dem Demo-Modell aus: eine gestreamte Antwort, Stop, eine beantwortete Frage,
eine gelöschte Unterhaltung. `nsh test` braucht weder Netzwerk noch Schlüssel.

## In Rust

In Rust sind die Komponenten dieselben (`ui::markdown(..)`, `ui::trace()`, `ui::use_questionnaire()`). Dass die App in TSX
geschrieben ist, hat einen einzigen Grund: In NSH 0.11 liefert `fetch` in Rust den ganzen Body, und nur in TSX liefert es
eine Antwort Stück für Stück. Eine Rust-App kann mit einem eigenen HTTP-Client streamen.

## Wie es weitergeht

- [Alle Komponenten](components/), live ausführbar
- [Eine Desktop-App in Rust](guides/rust-desktop-app/)
