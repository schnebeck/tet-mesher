# tet-mesher einsetzen

Diese Anleitung zeigt Schritt für Schritt, wie ein Programm mit `tet-mesher` ein Tetraedernetz erzeugt: Abhängigkeit
eintragen, Geometrie beschreiben, Kantenlängen festlegen, Vernetzer aufrufen, Ergebnis auswerten. Was dabei intern
geschieht, steht in [algorithm.md](algorithm.md) (Englisch).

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

## Häufige Fehler

| Fehler | Häufige Ursache | Abhilfe |
|---|---|---|
| `OpenShell { shell }` | Lücke, doppeltes oder verdrehtes Dreieck, oder zwei Bauteile mit verschiedenen Punkten an ihrer gemeinsamen Fläche | mit `open_edges` suchen, doppelte Punkte zusammenführen, alle Dreiecke gleich orientieren |
| `BadTriangle { shell, triangle }` | Index hinter dem Ende von `points` oder Dreieck mit doppelter Ecke | Dreiecksliste korrigieren |
| `NonFinitePoint { point }` | NaN oder Unendlich in einer Koordinate | Punkt korrigieren |
| `SizeField` | `smallest()` oder `largest()` ist null, negativ, unendlich oder smallest > largest | echte positive Schranken liefern |
| `FaceCount { shell }` | `with_faces` bekam mehr oder weniger Arten, als die Hülle Dreiecke hat | genau ein `Face` je Dreieck übergeben |
| `TooManyPoints { points, limit }` | Feld zu fein für die Größe der Geometrie | Feld vergröbern oder `point_limit` erhöhen; `points` zeigt, wie weit das Bauteil über der Grenze liegt |
| `Triangulation` | Selbstdurchdringung, doppelte Koordinaten oder sehr schlechte Oberflächendreiecke (lange, spitze Dreiecke, deren Umkugeln weit ins Bauteil reichen) | Oberfläche reparieren, Dreiecke besser formen und der Feldgröße annähern |

Mit gesetzter Umgebungsvariable `TET_MESHER_TRACE` schreibt der Vernetzer auf die Standardfehlerausgabe, was jede
Stufe getan hat. Scheitert die Randrekonstruktion, nennt er dort die Dreiecke, die er nicht ins Netz bringen konnte.
