# tet-mesher einsetzen

Diese Anleitung beginnt mit dem Kommandozeilenprogramm, das ohne eigenen Code vernetzt und prüft. Danach zeigt sie
Schritt für Schritt, wie ein Rust-Programm mit `tet-mesher` ein Tetraedernetz erzeugt: Abhängigkeit eintragen,
Geometrie beschreiben, Kantenlängen festlegen, Vernetzer aufrufen, Ergebnis auswerten, Netz prüfen, Dateien lesen
und schreiben. Was dabei intern
geschieht, steht in [algorithm.md](algorithm.md) (Englisch).

## Ohne Programmieren: das Kommandozeilenprogramm

Für den üblichen Weg von der Oberflächendatei zur Netzdatei genügt `tet-mesh`:

```bash
cargo install --git https://github.com/schnebeck/tet-mesher --bin tet-mesh
tet-mesh mesh bauteil.stl -o bauteil.inp --size 2.5
```

- **Eingabe:** eine oder mehrere Dateien `.stl` (Text oder binär) oder `.off`. Jede Hülle wird ein Bauteil; eine
  binäre STL- oder eine OFF-Datei ist eine Hülle, eine STL-Textdatei hat eine Hülle je `solid`. Ecken mit bitweise
  gleichen Koordinaten werden zusammengelegt, innerhalb einer Datei und über Dateien hinweg. Fast gleiche Ecken
  bleiben getrennt; `tet-mesh check` meldet sie als doppelte Knoten.
- **Kantenlänge:** `--size L` überall, ohne Angabe ein Zwanzigstel der Raumdiagonale. `--refine x,y,z,s` verlangt
  an einem Punkt die Länge `s`; von dort wächst sie um `--growth` (voreingestellt 0,3) je Längeneinheit Abstand,
  bis sie `--size` erreicht. Die Option darf mehrfach stehen. Die Oberflächendreiecke bleiben erhalten, sie sollten
  also in Oberflächennähe etwa so lang sein, wie das Feld es verlangt.
- **Ausgabe:** `-o datei.inp` schreibt `*NODE` (Knoten-Set `NALL`) und je Bauteil einen `*ELEMENT`-Block mit dem
  Element-Set `PART1`, `PART2`, …; `-o datei.msh` schreibt Gmsh-Format 2.2 als Text mit Oberflächendreiecken und
  Tetraedern, beide mit der Bauteilnummer plus eins gekennzeichnet. `--quadratic` schreibt C3D10 (Gmsh-Typ 11)
  mit Seitenmittenknoten auf den geraden Kanten. Knoten ohne Element fallen weg, die übrigen sind ab 1 nummeriert.
- **Größere Netze:** `--point-limit N` hebt die Grenze für Eingabe- und Innenpunkte je Bauteil an (voreingestellt
  60 000).
- **Gleich prüfen:** `--check` lässt alle Prüfungen auf das neue Netz und seine Oberfläche los.

`tet-mesh check DATEI` prüft eine Datei. Eine Oberfläche (`.stl`, `.off`) durchläuft die Oberflächenprüfungen,
ein Netz (`.inp`, `.msh`) die Elementprüfungen und die Oberflächenprüfungen auf dem Rand jedes Bauteils; mit
`--surface DATEI` (mehrfach möglich) kommt der Vergleich mit der Ausgangsoberfläche hinzu. `--quick` beschränkt
sich auf die schnellen Prüfungen, `--skip NAME` lässt eine weg (`edges`, `intersections`, `elements`,
`duplicates`, `faces`, `angles`, `reference`), `--min-angle` legt den Diederwinkel in Grad fest, unter dem ein
Tetraeder als entartet gilt.

```text
$ tet-mesh check cube.inp --surface data/cube.stl
cube.inp:
  1320 tetrahedra in 1 parts, 383 nodes, 0 of them no corner
  smallest dihedral angle 20.03 deg; below 1/5/10 deg: 0/0/0
  volume 1.000000000e3
  boundary area: mesh 6.000000000e2, reference 6.000000000e2, relative difference 0.00e0
  volume: mesh 1.000000000e3, reference 1.000000000e3, relative difference 4.32e-15
passed (0.011 s)
```

Jede Fehlerart erscheint mit ihrer Anzahl und bis zu zehn Beispielen (`--listed N`), benannt mit den Knoten- und
Elementnummern der Datei. Das Programm endet mit 0, wenn alles bestanden ist, mit 1 bei gefundenen Fehlern oder
gescheitertem Vernetzen und mit 2 bei falschen Argumenten oder unlesbaren Dateien.

Netze anderer Programme werden gelesen, wie sie sind: aus `.inp` die Blöcke `*NODE` und `*ELEMENT` (Typen, die mit
C3D4 oder C3D10 beginnen, die ersten vier Knoten als Ecken; andere Elementtypen werden gezählt und übergangen,
`*INCLUDE` wird abgelehnt), aus `.msh` 2.2 und 4.1 (Text) die Elemente der Typen 4 und 11. Das Bauteil eines
Elements ist sein `ELSET` in der Eingabedatei, seine physikalische Gruppe in Gmsh 2.2 und sein Volumen in Gmsh 4.1.

## Abhängigkeit eintragen

Die Bibliothek liegt nicht auf crates.io, sondern wird direkt aus dem Git-Repository eingebunden:

```toml
[dependencies]
tet-mesher = { git = "https://github.com/schnebeck/tet-mesher" }
```

Wer reproduzierbare Builds braucht, legt mit `rev = "..."` einen bestimmten Commit fest. `tet-mesher` selbst bringt
nur eine Abhängigkeit mit: `robust` für exakte geometrische Prädikate.

## Geometrie beschreiben

Eingabe ist ein `Input` aus einer Punktliste und einer oder mehreren Hüllen, deren Dreiecke auf diese Punkte
verweisen:

```rust
use tet_mesher::{Input, Shell};

let points: Vec<[f64; 3]> = vec![/* x, y, z */];
let shell = Shell::new(0, vec![/* [a, b, c] as indices into points */]);
let input = Input { points, shells: vec![shell] };
```

Jede Hülle umschließt genau ein Bauteil; ihre Nummer `part` tragen später alle Tetraeder dieses Bauteils. Damit der
Vernetzer arbeiten kann, muss eine Hülle

- **geschlossen** sein: Jede Kante gehört zu genau zwei Dreiecken der Hülle;
- **einheitlich orientiert** sein: Diese beiden Dreiecke durchlaufen die Kante in entgegengesetzter Richtung. Ob
  alle Normalen nach außen oder alle nach innen zeigen, spielt keine Rolle;
- **frei von Selbstdurchdringungen** sein und keine zwei Punkte mit gleichen Koordinaten enthalten.

Durchgehende Bohrungen und Löcher sind erlaubt. Ein vollständig eingeschlossener Hohlraum innerhalb derselben Hülle
bleibt dagegen nicht frei, sondern wird mit Tetraedern gefüllt.

**Mehrere Bauteile.** Jedes Bauteil bekommt eine eigene Hülle über derselben Punktliste. Berühren sich zwei
Bauteile, verwenden beide Hüllen an der gemeinsamen Fläche dieselben Punkte und dieselben Dreiecke, nur
entgegengesetzt orientiert. Der Vernetzer hält diese Fläche in beiden Bauteilen deckungsgleich; die Tetraeder
stoßen Knoten auf Knoten aneinander.

**Auflösung der Oberfläche.** Die Oberflächendreiecke bleiben erhalten. Der Vernetzer teilt sie, wo die
Randrekonstruktion es verlangt, vergröbert, verschiebt oder vernetzt sie aber nie neu. Deshalb sollten sie
ungefähr so lang sein, wie das Größenfeld es an der Oberfläche vorgibt. Ist die Oberfläche viel gröber als das
Feld, entstehen am Rand flache Tetraeder; ist sie viel feiner, werden die Tetraeder dort eben klein.

**Wände.** Dreiecke, deren Projektion auf die x-z-Ebene keine Fläche hat, gelten als Wände: Der Innentest entlang
y lässt sie aus, und die Randrekonstruktion klappt sie nie um. Wer seine Oberfläche aus ebenen Flächen und Wänden
aufbaut, etwa einen Zylinder, dessen Facetten nur beinahe senkrecht stehen, kann die Art jedes Dreiecks selbst
angeben:

```rust
use tet_mesher::{Face, Shell};

let shell = Shell::new(0, triangles).with_faces(kinds); // kinds: Vec<Face>, eine je Dreieck
```

Dann entscheidet die angegebene Art statt der Ecken; beim Teilen eines Dreiecks erben beide Hälften seine Art.

Vor dem Vernetzen lässt sich eine Hülle prüfen: `tet_mesher::closed(&shell)` meldet, ob sie geschlossen und
einheitlich orientiert ist, `open_edges(&shell)` listet die Kanten ohne Gegenstück, und
`enclosed_volume(&points, &shell)` liefert das umschlossene Volumen (positiv bei Normalen nach außen).

## Größenfeld wählen

Das Größenfeld gibt vor, wie lang die Kanten der Tetraeder im Inneren werden sollen. Für eine einheitliche
Kantenlänge genügt `UniformSize`:

```rust
use tet_mesher::UniformSize;

let field = UniformSize::new(2.5);
```

Für ein abgestuftes Netz implementiert man das Trait `SizeField` selbst, hier fein am Ursprung und nach außen
gröber:

```rust
use tet_mesher::SizeField;

struct Graded;

impl SizeField for Graded {
    fn size_at(&self, point: [f64; 3]) -> f64 {
        let distance = (point[0] * point[0] + point[1] * point[1] + point[2] * point[2]).sqrt();
        (0.5 + 0.3 * distance).min(5.0)
    }
    fn smallest(&self) -> f64 {
        0.5
    }
    fn largest(&self) -> f64 {
        5.0
    }
}
```

`smallest()` und `largest()` müssen echte Schranken von `size_at()` sein, denn sie bestimmen die Zellgrößen der
internen Suchgitter. Weiche Übergänge ergeben sich, wenn die Kantenlänge je Längeneinheit Abstand um höchstens
etwa eine halbe Einheit wächst; Sprünge im Feld zeigen sich als Sprünge in der Elementgröße.

## Vernetzer aufrufen

Der übliche Aufruf erledigt Tetraedrisierung und Qualitätsverbesserung in einem Zug:

```rust
use tet_mesher::{mesh, Options};

let (result, report) = mesh(&input, &field, &Options::default())?;
println!("{report}");
```

`Options::point_limit` begrenzt die Eingabe- und Innenpunkte je Teil, voreingestellt sind 60 000; die Punkte,
die das Wiederherstellen der Oberfläche einfügt, zählen nicht mit und haben eine eigene Schranke. Die Grenze fängt
ein Feld ab, das für die Geometrie viel zu fein ist. Wer größere Netze braucht, setzt sie herauf:

```rust
let options = Options { point_limit: 500_000 };
```

Beide Schritte lassen sich auch einzeln aufrufen, etwa um das Netz vor der Verbesserung zu betrachten:

```rust
use tet_mesher::{improve, tetrahedralize};

let mut result = tetrahedralize(&input, &field, &options)?;
let improvement = improve(&mut result);
println!("smallest dihedral angle {:.1} -> {:.1} degrees",
    improvement.before.smallest, improvement.after.smallest);
```

Wer danach selbst Punkte verschiebt, etwa auf einen echten Kreis, lässt die Punkte aus `fixed(&result)` an ihrem
Platz und ruft anschließend `polish(&mut result)` auf; das wiederholt Flips und Glättung.

## Ergebnis auswerten

Ein `Mesh` enthält

- `points`: zuerst die Eingabepunkte mit ihren ursprünglichen Nummern, danach die inneren Punkte und die Punkte,
  die Randrekonstruktion und Verbesserung hinzugefügt haben;
- `blocks`: je Hülle einen `Block` in der Reihenfolge der Hüllen, mit der Bauteilnummer `part` und den Tetraedern
  `tets`;
- `shells`: die Hüllen im aktuellen Zustand; jedes Dreieck ist Seitenfläche eines Tetraeders aus dem Block mit
  demselben Index;
- `recovered` und `rounds`: Punkte und Runden, die die Randrekonstruktion gebraucht hat.

Jedes Tetraeder `[a, b, c, d]` ist linear mit vier Eckknoten. Die Ecken sind so geordnet, dass `shape::volume6`
positiv ist: Von `d` aus gesehen laufen `a`, `b`, `c` gegen den Uhrzeigersinn. Für einen Löser genügt meist ein
Versatz der Nummern; das Beispiel `gmsh` zeigt, wie daraus eine Gmsh-Datei im Format 2.2 entsteht.

Der `Report` von `mesh()` fasst den Lauf zusammen: Anzahl der Punkte und Tetraeder, Punkte und Runden der
Randrekonstruktion sowie ein `Improvement` mit dem kleinsten Diederwinkel und den Anzahlen unter 1, 5 und 10 Grad
vor und nach der Verbesserung, dazu geteilte flache Tetraeder, Flips, Glättungsschritte und abgeschälte Tetraeder.

Für eigene Qualitätsprüfungen stellt das Modul `shape` die Funktionen `volume6`, `smallest_dihedral` und
`mean_ratio` bereit.

## Netz prüfen

Die Prüfung nimmt ein Netz des Vernetzers, ein aus einer Datei gelesenes Netz oder eine Oberfläche:

```rust
use tet_mesher::check::{validate, validate_mesh, validate_surface, Checks};
use tet_mesher::formats::{read_surface, read_tets};

let report = validate_mesh(&result, &Checks::default());   // gegen die eigenen Hüllen
assert!(report.passed(), "{report}");

let other = read_tets(std::path::Path::new("other.msh"))?;
let surface = read_surface(std::path::Path::new("part.stl"))?;
let report = validate(&other, Some(&surface), &Checks::quick());
println!("{report}");
```

`Checks` schaltet jede Prüfung einzeln und enthält die Grenzen: `min_angle` (Grad, voreingestellt 0,1),
`tolerance` (Abstandstoleranz relativ zur Raumdiagonale, voreingestellt 1e-9), `volume_tolerance` (relativ,
voreingestellt 1e-6) und `listed` (Beispiele je Fehlerart). `Checks::default()` prüft alles, `Checks::quick()` nur,
was einzelne Elemente, Flächen, Kanten und Knoten betrifft, und `Checks::none()` ist der Ausgangspunkt für eine
eigene Auswahl. Der `Report` enthält je Fehlerart ein `Finding` mit Anzahl und Beispielen, Zeilen mit den Kennzahlen
des Netzes und die Dauer der Prüfung; `report.count(Kind::FoldedFace)` fragt eine Art ab.

Die Fehlerarten:

| Art | gemeldet, wenn |
|---|---|
| `DegenerateTriangle` | ein Dreieck eine Ecke doppelt hat oder seine Ecken auf einer Geraden liegen |
| `OpenEdge`, `NonManifoldEdge` | eine Kante zu nur einem oder zu mehr als zwei Dreiecken ihrer Hülle gehört |
| `Orientation` | zwei Dreiecke ihre gemeinsame Kante in derselben Richtung durchlaufen |
| `SelfIntersection` | zwei Dreiecke einer Hülle sich über gemeinsame Ecken oder Kanten hinaus treffen |
| `Penetration` | Dreiecke zweier Hüllen sich kreuzen oder mit gleicher Normale in einer Ebene überlappen |
| `InvertedTet`, `DegenerateTet` | negatives Volumen; Volumen null oder kleinster Diederwinkel unter `min_angle` |
| `DuplicateNode` | zwei benutzte Knoten höchstens die Toleranz voneinander entfernt sind |
| `OverfullFace`, `FoldedFace` | eine Fläche zu mehr als zwei Tetraedern gehört; zwei Tetraeder auf derselben Seite ihrer Fläche liegen |
| `EdgeAngle` | sich die Diederwinkel um eine innere Kante nicht zu 360 Grad addieren |
| `OffSurface`, `Uncovered`, `Mismatch` | Randflächen neben der Ausgangsoberfläche liegen, diese nicht bedeckt ist oder Fläche bzw. Volumen abweichen |

Der Aufwand wächst etwa linear mit dem Netz. Bei 894 000 Tetraedern kosteten alle Prüfungen 5,5 % der
Vernetzungszeit, die schnellen 2,1 %. Die Randprüfungen sehen nur die Randflächen an; den größten Teil der Zeit
brauchen deshalb die Prüfungen der Volumenelemente.

## Dateien lesen und schreiben

`tet_mesher::formats` enthält die Leser und Schreiber des Kommandozeilenprogramms: `read_surface` (STL, OFF),
`read_tets` (`.inp`, `.msh`), dasselbe aus Text mit `parse_stl`, `parse_off`, `parse_inp`, `parse_msh`, sowie
`write_inp(&mesh, quadratic)` und `write_msh(&mesh, quadratic)`, die den Dateitext zurückgeben. Aus einer
`Surface` wird mit `to_input()` die Eingabe des Vernetzers; `Surface::merge` fügt mehrere zusammen und legt gleiche
Punkte zusammen. Lesefehler kommen als `FormatError` mit Zeilennummer.

## Häufige Fehler

| Fehler | Häufige Ursache | Abhilfe |
|---|---|---|
| `OpenShell { shell }` | Lücke, doppeltes oder verdrehtes Dreieck, oder zwei Bauteile mit verschiedenen Punkten an ihrer gemeinsamen Fläche | mit `open_edges` suchen, doppelte Punkte zusammenführen, alle Dreiecke gleich orientieren |
| `BadTriangle { shell, triangle }` | Index hinter dem Ende von `points` oder Dreieck mit doppelter Ecke | Dreiecksliste korrigieren |
| `NonFinitePoint { point }` | NaN oder Unendlich in einer Koordinate | Punkt korrigieren |
| `SizeField` | `smallest()` oder `largest()` ist null, negativ, unendlich oder smallest > largest | echte positive Schranken liefern |
| `FaceCount { shell }` | `with_faces` bekam mehr oder weniger Arten, als die Hülle Dreiecke hat | genau ein `Face` je Dreieck übergeben |
| `TooManyPoints { points, limit }` | Feld zu fein für die Größe der Geometrie | Feld vergröbern oder `point_limit` erhöhen; `points` zeigt, wie weit das Bauteil über der Grenze liegt |
| `Triangulation` | Selbstdurchdringung, doppelte Koordinaten, sehr schlechte Oberflächendreiecke (lange, spitze Dreiecke, deren Umkugeln weit ins Bauteil reichen) oder gekrümmte Flächen aus geteilten Rechtecken, deren vier Ecken auf einem Kreis liegen | `tet-mesh check` auf die Oberfläche anwenden, sie reparieren, Dreiecke besser formen und der Feldgröße annähern, benachbarte Punktringe gegeneinander verdrehen |

Mit gesetzter Umgebungsvariable `TET_MESHER_TRACE` schreibt der Vernetzer auf die Standardfehlerausgabe, was jede
Stufe getan hat. Scheitert die Randrekonstruktion, nennt er dort die Dreiecke, die er nicht ins Netz bringen konnte.
