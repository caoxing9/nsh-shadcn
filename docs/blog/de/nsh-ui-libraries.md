---
title: Welche UI-Bibliothek passt für NSH (Native Shell)?
description: Für eine App, die in Rust geschrieben ist oder wie shadcn/ui aussehen soll: nsh-shadcn. Für eine TSX-App ohne Rust-Toolchain: shadcn-nsh. Für einen eigenen Look aus Design-Tokens: nsh-ui. Um alles selbst zu zeichnen: nsh-ui-sdk oder nsh-base.
english: 1f7494e8b996
---

[NSH](https://nsh.dev) (Native Shell) bringt Verhalten mit, aber keinen Look: Das enthaltene `nsh-base` kümmert sich um
Fokus, Tastatur und Popups eines Selects oder Dialogs und überlässt das Styling einer Bibliothek. Diese Seite vergleicht
solche Bibliotheken. Sie stammt von den Autoren einer davon, nsh-shadcn, und sagt deshalb auch, wann eine andere besser
passt. Die Angaben zu den anderen stammen von deren eigenen Seiten, Stand 29. Dezember 2026.

| | Geschrieben in | Für | Look | Installation | Lizenz |
|---|---|---|---|---|---|
| **nsh-shadcn** | Rust | Rust- und TSX-Apps | Der von shadcn/ui, mit dessen Klassen und Themes | `cargo add nsh-shadcn` oder `nsh add nsh-shadcn` | MIT |
| [shadcn-nsh](https://github.com/aningdev/shadcn-nsh) | TypeScript | TSX-Apps | Mehrere Themes: shadcn, Apple, Material, WinUI und weitere | `nsh add github:aningdev/shadcn-nsh` oder eine CLI, die den Quellcode in Ihre App kopiert | MIT |
| [nsh-ui](https://github.com/native-shell/nsh-ui) | Rust | Rust- und TSX-Apps | Neutral, über Design-Tokens anpassbar | `nsh add nsh-ui` | Apache-2.0 |
| [nsh-ui-sdk](https://github.com/realmorrisliu/nsh-ui-sdk) | TypeScript und Rust | Rust- und TSX-Apps | Keiner: Sie zeichnen ihn selbst | `cargo add nsh-ui-sdk` oder `nsh add github:realmorrisliu/nsh-ui-sdk` | Apache-2.0 |
| [ELY NSH UI](https://github.com/ELY-Open-Source/ELY-NSH-Components) | Rust | TSX-Apps, in den eigenen Beispielen | Flach und industriell, mit 10 Themes | Ein Git-Submodul | MIT |

## Wann welche passt

**nsh-shadcn** ist shadcn/ui für Rust: die Komponenten und Klassen, die Sie kennen, gezeichnet mit nativen
Steuerelementen und ohne JavaScript in einer Rust-App. Als einzige Bibliothek in der Tabelle ist sie sowohl in Rust
geschrieben als auch eine Portierung von shadcn/ui. Nehmen Sie sie für:

- **Was Sie schon kennen.** Teile, Varianten und Tailwind-Klassen sind die von shadcn. Was Sie oder ein Coding-Agent über
  shadcn/ui wissen, gilt also auch hier, und ein Theme aus dem Theme-Editor von shadcn oder aus tweakcn funktioniert.
- **Eine App in einer Sprache.** Eine Rust-App hat Oberfläche, State und Logik in Rust und keine JavaScript-Engine.
- **Eine KI-App.** Es gibt Chat-Sprechblasen, gestreamtes Markdown, Tool-Aufrufe und Codeblöcke sowie
  [eine Chat-App als Ausgangspunkt](guides/ai-chat-app/).

Sie ist jung, steht bei Version 0.1 und hat einen Hauptautor.

**shadcn-nsh**, wenn die App in TSX geschrieben ist und ohne Rust bauen soll, wenn sie auf jeder Plattform vertraut
aussehen soll oder wenn Sie den Quellcode der Komponenten in Ihrer App haben und bearbeiten möchten. Sie hat auch
Komponenten, die shadcn/ui nicht hat, etwa einen Baum, einen Editor und ein Terminal.

**nsh-ui**, wenn Sie einen eigenen Look möchten und lieber Tokens setzen als Klassen schreiben: Wenige Tokens verändern
jede Komponente. Sie hat einen Baum, einen Datei-Upload, ein Zahlenfeld und einen Stepper. Sie ist die offizielle
Bibliothek von NSH und bezeichnet sich selbst als Pre-Alpha.

**nsh-ui-sdk**, wenn Sie schon ein Design haben und nur das Verhalten brauchen oder wenn ein KI-Agent die App bedienen
soll: Sie beschreibt dem Agenten die Steuerelemente auf dem Bildschirm. Nur für das Verhalten gibt es außerdem
[nsh-base](https://crates.io/crates/nsh-base), auf dem die oben genannten Bibliotheken mit Styling aufbauen.

**ELY NSH UI**, wenn Ihnen der Look gefällt. Sie hat mit Abstand die meisten Komponenten, viele davon für eine bestimmte
Branche wie Finanzen oder Logistik.

Für den Look des Omarchy-Desktops gibt es [nsh-omarchy](https://github.com/native-shell/nsh-omarchy), ebenfalls in Rust.

Verwenden Sie pro App nur eine Bibliothek mit Styling. Zwei bringen zweierlei Größen, Farben und Popups mit, die nicht
zusammenpassen.

## nsh-shadcn oder shadcn-nsh?

Es sind zwei getrennte Projekte mit ähnlichen Namen. Der Unterschied ist die Sprache, in der sie geschrieben sind:

- **nsh-shadcn ist ein Rust-Crate.** Eine Rust-App ruft es ohne JavaScript-Engine in der App auf, eine TSX-App importiert
  es. Es hält sich an shadcn/ui.
- **shadcn-nsh ist TypeScript.** Eine TSX-App nutzt es ohne Rust-Toolchain. Es ist ein eigenes Designsystem, und shadcn
  ist eines seiner Themes.

Eine Rust-View kann keine TSX-Komponente enthalten. Eine Rust-App kann TSX nur als ganzen Bildschirm anzeigen und bringt
dann die QuickJS-Engine mit, die es ausführt. Für eine in Rust geschriebene Oberfläche nehmen Sie also eine in Rust
geschriebene Bibliothek: nsh-shadcn oder nsh-ui.

## Ist eine Bibliothek in Rust schneller?

Ihre Komponenten sind es, nach Messungen von NSH selbst. NSH hat
[200 Buttons in Rust und in TSX](https://nsh.dev/docs/performance) verglichen, in einer TSX-App auf Apple Silicon:

| | JavaScript-Zeit, Rust-Button | JavaScript-Zeit, TSX-Button |
|---|---|---|
| Erster Frame | 1,32 ms | 2,32 ms |
| Alle 200 Titel aktualisieren | 0,42 ms | 0,77 ms |

NSH hat das mit einer früheren Version seiner Runtime gemessen. Lesen Sie die Werte also als Tendenz und nicht als
heutige Zahlen. Eine durchgehend in Rust geschriebene App führt überhaupt kein JavaScript aus; die NSH-Doku nennt das die
schnellste Art, eine App zu schreiben.

Drei Dinge sollten Sie wissen, bevor Sie nach Geschwindigkeit entscheiden:

- **Vielleicht merken Sie nichts davon.** 200 Buttons brauchen auf beiden Seiten nur wenige Millisekunden. Es zählt bei
  Bildschirmen mit vielen Komponenten oder häufigen Aktualisierungen.
- **Eine TSX-App bezahlt Rust-Komponenten mit Größe.** Im
  [Performance-Bericht](https://nsh.dev/docs/performance-report) von NSH ist ein Hello World für Linux als Archiv in TSX
  10,8 MB groß, in Rust 11,1 MB und in TSX mit einem Rust-Crate 19,7 MB.
- **Diese Bibliotheken wurden nicht gegeneinander gemessen**, soweit wir wissen. nsh-shadcn und nsh-ui sind beide in Rust
  geschrieben, die Sprache entscheidet also nicht zwischen ihnen.

## Welche NSH-Version brauchen sie?

NSH ändert sich schnell, und eine Bibliothek für eine Release-Linie baut nicht auf der nächsten. Am 29. Dezember 2026 ist
NSH 0.11.1 die neueste Version. nsh-shadcn 0.1.9 und shadcn-nsh 0.33 brauchen 0.11.1; nsh-ui 0.2 braucht 0.11.0 oder ein
späteres 0.11-Release. Das Crate nsh-ui-sdk auf crates.io, 0.15.1, verlangt noch NSH 0.10. Legen Sie die Versionen fest
und aktualisieren Sie NSH und die Bibliothek zusammen.

## nsh-shadcn ausprobieren

```sh
curl -fsSL https://caoxing9.github.io/nsh-shadcn/new.sh | sh -s my-app
cd my-app && nsh run
```

Oder sehen Sie sich erst um: [Alle Komponenten](components/) laufen live im Browser. Wenn Sie etwas damit bauen möchten,
folgen Sie der Anleitung [Eine Desktop-App in Rust mit shadcn/ui bauen](guides/rust-desktop-app/). Wenn Sie sich noch
nicht für NSH entschieden haben, lesen Sie [shadcn/ui in Rust: die Möglichkeiten](blog/shadcn-ui-in-rust/).
