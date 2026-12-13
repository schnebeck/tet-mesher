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

## Ausprobieren ohne eigenen Code

Zur Bibliothek gehört das Kommandozeilenprogramm `tet-mesh`. Es liest Oberflächen aus gängigen Dateien, schreibt
Netze für CalculiX, Abaqus und Gmsh und prüft Oberflächen wie Netze, auch solche aus anderen Programmen. Nötig ist
nur eine Rust-Installation:

```bash
cargo install --git https://github.com/schnebeck/tet-mesher --bin tet-mesh
# oder im geklonten Verzeichnis: cargo build --release, das Programm liegt dann in target/release/tet-mesh
```

Im Verzeichnis `data/` liegen zwei Beispiele zum Loslegen: ein Würfel mit 10 mm Kantenlänge (`cube.stl`) und ein
Zylinder mit durchgehender Bohrung (`tube.off`).

```bash
# Tetraeder mit 2 mm Kantenlänge, als CalculiX/Abaqus-Datei und als Gmsh-Datei, gleich anschließend geprüft
tet-mesh mesh data/cube.stl -o cube.inp -o cube.msh --size 2 --check

# quadratische C3D10-Elemente: 2 mm im Allgemeinen, 0,8 mm an einem Punkt der oberen Kante, nach außen gröber
tet-mesh mesh data/tube.off -o tube.inp --size 2 --refine 10,0,20,0.8 --quadratic

# ein Netz gegen die Oberfläche prüfen, aus der es entstand, oder Oberfläche und Netz für sich allein
tet-mesh check cube.inp --surface data/cube.stl
tet-mesh check anderes-programm.msh
tet-mesh check bauteil.stl
```

`tet-mesh help` zeigt alle Optionen. Nach dem Vernetzen steht der Qualitätsbericht auf dem Bildschirm: Punkte,
Elemente und der kleinste Diederwinkel vor und nach der Verbesserung. Schlägt das Vernetzen fehl oder findet eine
Prüfung einen Fehler, endet das Programm mit dem Code 1; bei falschen Argumenten oder unlesbaren Dateien mit 2.

Gelesen werden Oberflächen als STL (Text und binär, jeder `solid` einer Textdatei wird ein eigenes Bauteil) und
OFF, Netze als CalculiX/Abaqus-`.inp` (`*NODE` und `*ELEMENT` der Typen C3D4… und C3D10…) sowie als Gmsh-`.msh`
in den Textformaten 2.2 und 4.1. Geschrieben werden `.inp` mit C3D4 oder C3D10 und einem Element-Set je Bauteil
und Gmsh-`.msh` 2.2 (Text) einschließlich der Oberflächendreiecke.

Mehrere Oberflächendateien ergeben mehrere Bauteile. Punkte mit gleichen Koordinaten werden zusammengelegt;
Bauteile mit einer gemeinsamen, gleich triangulierten Fläche haben dort also dieselben Knoten. Bei quadratischen
Elementen liegen die Seitenmittenknoten auf den geraden Kanten und werden von Nachbarelementen und Nachbarbauteilen
gemeinsam benutzt.

### Die Prüfungen

Dieselben Prüfungen gibt es in der Bibliothek (`tet_mesher::check`, Auswahl über `Checks`) und im Programm:

- **Oberflächen und Netzränder:** entartete Dreiecke, offene und mehrfach benutzte Kanten, uneinheitliche
  Orientierung, Selbstdurchdringung innerhalb einer Hülle und Durchdringung zwischen Hüllen (bloßes Berühren gilt
  als Kontakt, nicht als Fehler), doppelte Knoten;
- **Tetraeder:** umgestülpte und entartete Elemente (exaktes Vorzeichen des Volumens, kleinster Diederwinkel unter
  einer Grenze, voreingestellt 0,1 Grad), Flächen mit mehr als zwei Elementen, gefaltete Flächen mit beiden
  Nachbarn auf derselben Seite und Winkelsummen um innere Kanten, die von 360 Grad abweichen. Letzteres deckt
  überlappende Elemente auch dann auf, wenn jede einzelne Fläche in Ordnung aussieht;
- **gegen die Ausgangsoberfläche:** Jede Randfläche liegt auf der Oberfläche, jede Stelle der Oberfläche ist
  bedeckt, Randfläche und Volumen stimmen überein. Überlappende Elemente fallen als zu großes Volumen auf.

Schnitte und Orientierungen entscheiden exakte Prädikate. Flächen und Kanten werden durch Sortieren zugeordnet,
Knoten über Hashing, Dreieckspaare über ein gleichmäßiges Gitter; der Aufwand wächst damit etwa linear mit dem Netz.
Ein Würfel mit 894 000 Tetraedern (`cargo run --release --example cube -- 0.02`) brauchte zum Vernetzen 65 s, für
alle Prüfungen 3,6 s (5,5 % der Vernetzungszeit) und für die schnellen Prüfungen (`Checks::quick()`, `--quick`)
1,4 s (2,1 %), jeweils auf einem Thread eines Vierkern-Arbeitsplatzrechners.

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
- **Dateien und Prüfungen:** Leser für STL, OFF, `.inp` und `.msh`, Schreiber für `.inp` und `.msh` (linear oder
  quadratisch) und eine Prüfung von Oberflächen und Tetraedernetzen, nutzbar aus der Bibliothek wie über das
  Programm `tet-mesh`.

## Was sie voraussetzt und wo ihre Grenzen liegen

`tet-mesher` erledigt eine Aufgabe und braucht dafür eine saubere Eingabe:

- **Die Oberfläche liefert der Aufrufer.** Jede Hülle muss geschlossen, einheitlich orientiert und frei von
  Selbstdurchdringungen sein und darf keine doppelten Punkte enthalten. Geschlossenheit und Orientierung prüft die
  Bibliothek; Selbstdurchdringungen erkennt und repariert sie nicht.
- **Die Oberfläche bleibt erhalten.** Eingabedreiecke werden bei Bedarf geteilt, aber nie vergröbert oder
  verschoben. Am besten werden die Elemente, wenn die Oberflächendreiecke etwa so lang sind, wie das Feld es
  verlangt.
- **Lineare Tetraeder.** Elemente mit vier Knoten auf den gegebenen ebenen Dreiecken. Gekrümmte Flächen bildet die
  übergebene Triangulierung ab. Die Schreiber setzen auf Wunsch Seitenmittenknoten für quadratische Elemente in
  die Mitte der geraden Kanten; sie auf eine gekrümmte Fläche zu schieben, bleibt Sache des Aufrufers.
- **Durchgangslöcher ja, eingeschlossene Hohlräume nein.** Eine Hülle darf beliebig viele Durchbrüche haben; ein
  Hohlraum, der vollständig in derselben Hülle eingeschlossen ist, wird mit Tetraedern gefüllt.
- **Punktgrenze.** Eine einstellbare Grenze (voreingestellt 60 000 Eingabe- und Innenpunkte je Bauteil) beendet
  Läufe, deren Feld für die Geometrie viel zu fein ist.
- **Oben ist y.** Der Innentest schickt seine Strahlen entlang y, Dreiecke parallel zu y gelten als Wände. Stehen
  Facetten nur beinahe senkrecht, gibt der Aufrufer die Art jedes Dreiecks mit `Shell::with_faces` selbst vor.
- **Ein Thread je Lauf.** Ein Aufruf rechnet im aufrufenden Thread; mehrere Läufe können parallel in eigenen
  Threads laufen.
- **Gekrümmte Flächen aus CAD-Exporten.** Wird ein Zylinder als Streifen aus Rechtecken exportiert, die jeweils in
  zwei Dreiecke zerfallen, liegen vier Ecken benachbarter Dreiecke auf einem Kreis. Die Oberflächenrückgewinnung
  teilt dann immer weiter und gibt schließlich auf (`Triangulation`). Gut vernetzen lassen sich Oberflächen, deren
  Punktringe gegeneinander verdreht sind wie in `data/tube.off`, oder solche, die vorher mit annähernd
  gleichseitigen Dreiecken neu vernetzt wurden.
- **Grenzen der Prüfungen.** Ob sich zwei Hüllen berühren oder durchdringen, wird Dreieckspaar für Dreieckspaar
  entschieden. Hüllen, die sich genau entlang gemeinsamer Kanten oder Ecken kreuzen, bleiben unbemerkt, und ein
  Durchgang genau entlang der Kanten einer Hülle zählt als Kontakt. Der Volumenvergleich mit einer
  Ausgangsoberfläche findet auch diese Fälle. Der Vergleich mit der Ausgangsoberfläche arbeitet mit einer
  Abstandstoleranz (relativ 1e-9 der Raumdiagonale), weil die Mittelpunkte geteilter Oberflächenkanten gerundet
  sind.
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

- [docs/howto.de.md](docs/howto.de.md): Kommandozeilenprogramm, Eingabe, Größenfelder, Aufruf, Auswertung,
  Prüfung eines Netzes, Dateiformate, häufige Fehler
- [docs/algorithm.md](docs/algorithm.md): der Ablauf Stufe für Stufe mit allen Konstanten (Englisch)
- [examples/cube.rs](examples/cube.rs): `cargo run --example cube -- 0.1` vernetzt einen Einheitswürfel, gibt
  Anzahlen und Winkel aus und stellt die Dauer der Prüfungen der Vernetzungszeit gegenüber
- [data/](data): die Beispieloberflächen `cube.stl` und `tube.off`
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
