# Changelog

## 0.2.0 – 2026-11-29

- **SimplePDF heißt jetzt Blattwerk.** Programm, Fenstertitel, Installer und Downloads tragen den neuen Namen: `Blattwerk-win-Setup.exe`, `Blattwerk-win-Portable.zip`, Programmdatei `blattwerk.exe`. OSC-Befehle, Ports und Kommandozeilenoptionen bleiben gleich.
- **Bestehende SimplePDF-Installationen werden nicht aktualisiert.** Der Installer legt Blattwerk unter `%LocalAppData%\Blattwerk` neben ein vorhandenes SimplePDF. SimplePDF danach unter *Einstellungen → Apps* deinstallieren und Verknüpfungen auf `%LocalAppData%\Blattwerk\current\blattwerk.exe` umstellen. Das Protokoll liegt jetzt in `%LocalAppData%\Blattwerk\blattwerk.log`.
- Die Umgebungsvariablen heißen `BLATTWERK_…`; die alten `SIMPLEPDF_…` funktionieren weiter.
- **Linux:** Blattwerk läuft unter Linux, als Flatpak (`blattwerk-<version>-linux-x86_64.flatpak`) und als portables Archiv (`blattwerk-<version>-linux-x86_64.tar.gz`). „Clicker global“ gibt es dort nicht; Dateien per Drag & Drop öffnen geht unter Wayland nicht. Protokoll unter `~/.local/state/blattwerk/blattwerk.log`.
- Pdfium ist auf eine feste Version festgelegt (chromium/8179), damit jeder Build dieselbe Bibliothek mitbringt.
- **Signalfarben wie in Stellwerk und Bildwerk:** Die aktuelle Seite ist grün gerahmt, die nächste orange, „SCHWARZ“ samt Rahmen und Knopf rot, und solange die Ausgabe läuft, steht neben dem Knopf grün „Ausgabe läuft · <Monitor>“. Vorher war Orange zugleich aktuelle Seite und Schwarz, und die laufende Ausgabe hatte keine Farbe.
- **Begriffe wie in der Familie:** Der Modus „Vollbild“ heißt „Einzelseite“ (Vollbild meint nur noch ein Fenster, das den Monitor füllt), über dem Livebild steht „Programm · Seite N“, über der nächsten Seite „Vorschau · Seite N“. Die OSC-Werte `fullscreen`/`overview` bleiben.
- **Vollständiger Tastenhinweis:** Die Statuszeile nennt jetzt alle Tasten, auch U, F, `.`, Pos1/Ende, Leertaste, Enter und Rücktaste, und was Esc tut (Ausgabe beenden). Hinweis und Tastenauswertung lesen dieselbe Tabelle.
- **Fenstertitel „<Ordner> – Blattwerk“:** Der Titel des Steuerfensters nennt den geöffneten Ordner und folgt einem Ordnerwechsel. Die Versionsnummer steht nicht mehr im Titel; `blattwerk --version` und das Protokoll nennen sie.
- **Hinweis bei nur einem Monitor:** Neben dem Ausgabe-Knopf steht dann gelb „Nur ein Monitor – die Ausgabe verdeckt die Steuerung. Esc beendet die Ausgabe.“
- **Fernsteuerung in der Statuszeile:** Unten rechts steht mit grünem Punkt „Fernsteuerung: OSC 9000 bereit“, mit dem Port, der wirklich geöffnet ist, dahinter gegebenenfalls „Rückmeldung an <Adresse>“. Ist der Port belegt, steht dort rot „Fernsteuerung: Port 9000 belegt“ mit dem nächsten Schritt. Vorher stand oben rechts „OSC: udp 0.0.0.0:9000“ bzw. „OSC: aus“.
- **Immer dunkel:** Das Steuerfenster ist ab Werk dunkel, auch wenn das System auf Hell steht. Vorher folgte es dem Systemthema.
- **Fehlermeldungen auf Deutsch mit dem nächsten Schritt:** z. B. „Pdfium fehlt – PDFs lassen sich nicht öffnen. Die Datei … neben die Programmdatei legen oder Blattwerk neu installieren“ oder „… lässt sich nicht öffnen: sie ist mit einem Kennwort geschützt“. Eine Meldung verschwindet mit der nächsten Aktion an Datei, Ordner oder Ausgabe oder per ✕; vorher blieb sie neben dem neuen Zustand stehen. Was den ganzen Lauf betrifft (Pdfium fehlt, Rückmeldung nicht möglich), bleibt stehen; vorher verschwand es beim ersten Öffnen einer Datei.

## 0.1.5 – 2026-10-26

- Bildanpassung pro PDF: Ränder links/rechts/oben/unten beschneiden, A4-quer-auf-16:9-Vorgabe und optional auf die Ausgabe strecken. Vorschau und Ausgabe zeigen dieselbe Anpassung. Einstellungen werden während der Sitzung pro Datei gemerkt.
- Endlose Neuzeichenschleife unter Windows behoben: Die Vorschau aktualisiert sich auch bei fokussierter Vollbildausgabe.

## 0.1.3 – 2026-10-26

- Neu gebaut aus dem aktuellen Stand. Der Installer von 0.1.2 enthielt die Fixes vom Schluss möglicherweise nicht vollständig. Ein installiertes 0.1.2 wird damit sauber aktualisiert.

## 0.1.2 – 2026-10-25

- **Vorschau bleibt nicht mehr stehen:** Wenn Windows ein Bild verwirft (z. B. nach dem Maximieren oder wenn ein anderes Fenster auf einem anderen Monitor in den Vollbildmodus geht), zeichnet SimplePDF nach 100 ms neu. Das passiert auch, wenn ein Fenster wieder sichtbar wird oder den Fokus bekommt. Vorher zeigte die Vorschau nach Seitenwechseln per OSC oder Clicker teils den alten Stand.
- **Vorschau im Seitenverhältnis der Ausgabe:** Die Vorschau hat das Seitenverhältnis des Ausgabe-Monitors (16:9, wenn keiner bekannt ist), auch im maximierten Fenster. Die Vorschau der nächsten Seite nutzt die restliche Breite.
- **Skript `package-windows.ps1`:** Es bricht nicht mehr ab, wenn die Ausgabe umgeleitet wird.

## 0.1.1 – 2026-10-25

- **Clicker global (Windows):** Solange die Ausgabe läuft, blättern Bild auf/ab und ←/→ auch dann, wenn ein anderes Programm den Fokus hat. Das lässt sich über die Checkbox „Clicker global“ abschalten. Sind Tasten schon von einem anderen Programm belegt, zeigt die Leiste „nur 3/4 Tasten frei“.
- **Ausgabe bleibt sichtbar:** Liegt die Ausgabe auf einem anderen Monitor als das Steuerfenster, bleibt sie im Vordergrund.
- **Versionsnummer** im Fenstertitel.
- **Installer:** Velopack-Installer (`SimplePDF-win-Setup.exe`) und eine Portable-Version. Die Installation läuft pro Benutzer, ohne Adminrechte, und legt Verknüpfungen im Startmenü und auf dem Desktop an.

## 0.1.0 – 2026-10-25

- Erste Version: Steuerfenster mit Dateiliste, Live-Vorschau, nächster Seite und Seitenraster. Ausgabe im Vollbild mit den Modi Vollbild und Übersicht, Schwarzbild.
- Steuerung per Tastatur, Presenter-Clicker und OSC (UDP 9000), mit Status-Feedback an Companion (`--feedback`).
- PDF oder Ordner per Drag & Drop öffnen.
