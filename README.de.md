# tet-mesher

**Deutsch** · [English](README.md)

> **tet-mesher** – füllt geschlossene Dreiecksoberflächen mit Tetraedern, abgestuft nach einem Größenfeld, in reinem Rust

Aus einer geschlossenen Dreiecksoberfläche macht `tet-mesher` ein Volumennetz aus linearen Tetraedern, wie es ein
FE-Löser braucht. Man übergibt die Punkte und Dreiecke eines oder mehrerer Bauteile und eine Funktion, die sagt, wie
lang die Kanten an welcher Stelle sein sollen. Zurück kommen die Tetraeder jedes Bauteils, mit gemeinsamen Knoten
überall dort, wo sich Bauteile berühren, und ein kurzer Bericht über die Netzqualität.

Entstanden ist die Bibliothek als Volumenvernetzer des Schraubenverbindungs-Programms MCalc. Dort vernetzt sie
Pakete aus Platten, Schrauben und Scheiben, fein um die Schrauben herum und grob weit davon entfernt. Die Bibliothek
enthält den allgemeinen Kern dieses Vernetzers, ohne alles, was nur für Schraubenverbindungen gilt.

## Was sie kann

- **Mehrere Bauteile in einem Lauf:** Jedes Bauteil hat eine eigene geschlossene Hülle. Teilen sich zwei Bauteile
  eine Fläche, bekommen beide dort dieselben Dreiecke und Knoten; Kontaktpaare und verklebte Fugen liegen Knoten
  auf Knoten.
- **Abgestufte Netze:** Über das Trait `SizeField` bestimmt man die gewünschte Kantenlänge an jedem Punkt;
  `UniformSize` deckt den einfachen Fall ab. Die inneren Punkte stammen aus einem Octree, der dem Feld folgt.
- **Robuster Delaunay-Kern:** Bowyer-Watson-Einfügung in Morton-Reihenfolge mit exakten adaptiven Prädikaten.
  Lawson-Flips und Kantenteilungen stellen die Oberfläche wieder her; die Seitenflächen der Tetraeder bedecken
  jedes Eingabedreieck lückenlos.
- **Qualitätsverbesserung:** Flache Tetraeder werden geteilt, schlechte umgeklappt (2-3-Flips und Kantenentfernung),
  innere Punkte geglättet und flach auf freien Oberflächen liegende Splitter abgeschält. Jede Änderung muss den
  kleinsten Diederwinkel vergrößern; das schlechteste Element wird also nie schlechter.
- **Klares Ergebnis:** Ein `Report` nennt Punkt- und Elementzahl sowie den kleinsten Diederwinkel vorher und
  nachher. Ungeeignete Eingaben lehnt die Bibliothek vor jeder Rechnung mit einem benannten `Error` ab.
- **Reproduzierbar und schlank:** Gleiche Eingabe ergibt immer dasselbe Netz. Einzige Abhängigkeit ist `robust`.

## Was sie voraussetzt und wo ihre Grenzen liegen

`tet-mesher` erledigt eine Aufgabe und braucht dafür eine saubere Eingabe:

- **Die Oberfläche liefert der Aufrufer.** Jede Hülle muss geschlossen, einheitlich orientiert und frei von
  Selbstdurchdringungen sein und darf keine doppelten Punkte enthalten. Geschlossenheit und Orientierung prüft die
  Bibliothek; Selbstdurchdringungen erkennt und repariert sie nicht.
- **Die Oberfläche bleibt erhalten.** Eingabedreiecke werden bei Bedarf geteilt, aber nie vergröbert oder
  verschoben. Am besten werden die Elemente, wenn die Oberflächendreiecke etwa so lang sind, wie das Feld es
  verlangt.
- **Lineare Tetraeder.** Elemente mit vier Knoten auf den gegebenen ebenen Dreiecken. Gekrümmte Flächen bildet die
  übergebene Triangulierung ab; Seitenmittenknoten für quadratische Elemente ergänzt bei Bedarf der Aufrufer.
- **Durchgangslöcher ja, eingeschlossene Hohlräume nein.** Eine Hülle darf beliebig viele Durchbrüche haben; ein
  Hohlraum, der vollständig in derselben Hülle eingeschlossen ist, wird mit Tetraedern gefüllt.
- **Punktgrenze.** Eine einstellbare Grenze (voreingestellt 60 000 Eingabe- und Innenpunkte je Bauteil) beendet
  Läufe, deren Feld für die Geometrie viel zu fein ist.
- **Oben ist y.** Der Innentest schickt seine Strahlen entlang y, Dreiecke parallel zu y gelten als Wände. Stehen
  Facetten nur beinahe senkrecht, gibt der Aufrufer die Art jedes Dreiecks mit `Shell::with_faces` selbst vor.
- **Ein Thread je Lauf.** Ein Aufruf rechnet im aufrufenden Thread; mehrere Läufe können parallel in eigenen
  Threads laufen.
- **Keine feste Winkelschranke.** Die Verbesserung hebt den kleinsten Diederwinkel so weit, wie ihre Flips und
  Verschiebungen es erlauben, sichert aber keinen festen Mindestwert zu.

## Beispiel

```toml
[dependencies]
tet-mesher = { git = "https://github.com/schnebeck/tet-mesher" }
```

```rust
use tet_mesher::{mesh, Input, Options, Shell, UniformSize};

fn main() -> Result<(), tet_mesher::Error> {
    // Unit cube: eight corners, two triangles per side, normals outward.
    let points = vec![
        [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 1.0], [0.0, 1.0, 1.0],
    ];
    let triangles = vec![
        [0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7], [0, 1, 5], [0, 5, 4],
        [2, 3, 7], [2, 7, 6], [1, 2, 6], [1, 6, 5], [0, 4, 7], [0, 7, 3],
    ];
    let input = Input { points, shells: vec![Shell::new(0, triangles)] };

    let (result, report) = mesh(&input, &UniformSize::new(0.25), &Options::default())?;
    println!("{report}");
    println!("{} tetrahedra in part {}", result.blocks[0].tets.len(), result.blocks[0].part);
    Ok(())
}
```

## Dokumentation und Beispiele

- [docs/howto.de.md](docs/howto.de.md): Eingabe, Größenfelder, Aufruf, Auswertung, häufige Fehler
- [docs/algorithm.md](docs/algorithm.md): der Ablauf Stufe für Stufe mit allen Konstanten (Englisch)
- [examples/cube.rs](examples/cube.rs): `cargo run --example cube -- 0.1` vernetzt einen Einheitswürfel und gibt
  Anzahlen und Winkel aus
- [examples/gmsh.rs](examples/gmsh.rs): `cargo run --example gmsh -- boxes.msh` vernetzt zwei aneinanderliegende
  Quader und schreibt eine Gmsh-Datei (Format 2.2, ASCII)
- [CHANGELOG.md](CHANGELOG.md) (Englisch)

## Entwicklung

```bash
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Ist die Umgebungsvariable `TET_MESHER_TRACE` gesetzt, beschreibt der Vernetzer jede Stufe auf der
Standardfehlerausgabe.

## Lizenz

Copyright (C) 2026 Thorsten Schnebeck.

`tet-mesher` ist freie Software unter der GNU General Public License, Version 3 oder neuer (`GPL-3.0-or-later`).
Der vollständige Text steht in [COPYING](COPYING) und [LICENSES/GPL-3.0-or-later.txt](LICENSES/GPL-3.0-or-later.txt).
Es gibt keine Gewährleistung, soweit gesetzlich zulässig.
