# FrostBound Remake 2.0

[Русский](README.md) · [English](README.en.md) · **Deutsch** · [Українська](README.uk.md)

**Städtebau und Überleben im Winter · Windows x64 · Einzelspieler**

In 60 Tagen öffnet der Pass. Zwei Überlebende erreichen mit 40 Brettern eine Lichtung. Du könntest sofort ein Feuer anzünden, aber dann reicht das Holz nicht mehr für ein Sägewerk. Was baust du zuerst?

[2.0.0 herunterladen](https://github.com/birelka/frostbound/releases/tag/remake-2.0.0) · [Was ist neu?](docs/remake/changes.de.md) · [itch.io](https://birelka.itch.io/frostbound) · [Version 0.7.0](https://github.com/birelka/frostbound/releases/tag/v0.7.0)

![Nordmetropole, Tag 33](screenshots/remake/capital.jpg)

[Trailer · MP4 · 0:26](https://github.com/birelka/frostbound/releases/download/remake-2.0.0/FrostBound-Remake-2.0-DE-Shorts.mp4) · [Untertitel · SRT](https://raw.githubusercontent.com/birelka/frostbound/remake-2.0.0/docs/remake/shorts/FrostBound-DE.srt)

## Installation und Sprache

Für Windows 10/11 x64 mit DirectX 12. Starte `FrostBound-Remake-2.0.0-Setup.exe` oder entpacke die gesamte Datei `FrostBound-Remake-2.0.0-Win64.zip` und öffne `frostbound.exe`. Lass die Ordner `Engine` und `frostbound_ue` neben der EXE liegen. Der Unreal Editor wird zum Spielen nicht benötigt.

Das Installationsprogramm ist nicht digital signiert. Prüfe Downloads von GitHub mit `Get-FileHash` in PowerShell. Vergleiche den Wert mit `SHA256SUMS.txt` unter „Assets“ auf der Release-Seite. Bei einer Abweichung solltest du die Datei nicht ausführen.

Wähle oben rechts im Menü **RU / EN / DE / UK** oder öffne **F1 → Sprache**. Das Spiel speichert deine Wahl. Die Menüs, der Prolog, das Tutorial und frühere Einträge in der Chronik wechseln sofort die Sprache. Mit `-FrostLang=de` legst du die Sprache beim Start fest. Weitere Optionen: `en`, `ru`, `uk`.

## Deine erste Nacht

Wähle **Tutorial**. Im Textprolog blätterst du mit `Enter` vor und mit `←` zurück. Über **Prolog überspringen** gelangst du direkt auf die Lichtung. Das Tutorial begleitet dich in 18 Schritten durch eine normale Partie. Eine Markierung zeigt dir die passende Schaltfläche. Bei wichtigen Entscheidungen hält die Zeit an.

1. Öffne **Arbeit** (`J`) und klicke beim Bautrupp auf `+`. Eine Arbeitskraft ist frei. Jedes Mitglied erhöht das Bautempo auf allen Baustellen um 50 %. Mit fünf Personen baust du 3,5-mal so schnell.
2. Drücke `F` und wähle die Nummer eines freien Bauplatzes. Ein Sägewerk kostet 25 Holz. Drücke `C` und lass die Zeit laufen. Der Bauarbeiter räumt Schnee, stellt das Gerüst auf und bringt die Bretter an. Mit einem Bauarbeiter dauert das 3,4 Spielstunden statt fünf.
3. Drücke `J`, dann `−` beim Bautrupp und `+` beim Sägewerk. Nimm morgens die Menschen am Tor auf. Sie bringen Holz und Nahrung mit.
4. Baue für 30 Holz ein Kohlebergwerk (`Q`) und für 25 eine Jagdhütte (`E`). Teile beiden Gebäuden Personal zu. Spare weitere 30 Holz, um das Feuer anzuzünden (`G`). Damit es weiterbrennt, brauchst du Kohle.
5. Schicke mit `M` kostenlos eine Patrouille in den Nebel, bis zu 95 m vom Feuer entfernt. Der Späher erkundet den Weg. Eine neue Route kostet 20 Nahrung, eine Reise für Vorräte 25. Berichte findest du in der Chronik (`N`).
6. Baue für 50 Holz eine Werkstatt (`T`) und teile eine Arbeitskraft für Stahl und Waffen ein. Baue unter `L` einen Mauerabschnitt für 20 Holz und 6 Stahl. Verbessere unter `H` das Hauptfeuer für 20 Holz und 15 Stahl. Die Stadt wird 4 °C wärmer und ein weiterer Bauring öffnet sich.
7. Speichere die Partie oder überspringe diesen Schritt, um den bisherigen manuellen Spielstand zu behalten. Spiele in derselben Stadt weiter. Im Menü kannst du das Tutorial beenden und wieder einschalten.

![Tutorial: einen Bauplatz für das Sägewerk wählen](screenshots/remake/tutorial-de.jpg)

| ![Schneeräumen auf dem Platz](screenshots/remake/builder.jpg) | ![Bau eines Sägewerks](screenshots/remake/sawmill.jpg) | ![Der Späher am Bergwerk](screenshots/remake/scout.jpg) |
|---|---|---|
| Schneeräumen auf dem Platz | Bau eines Sägewerks | Der Späher am Bergwerk |

## Fünf Schneestürme überstehen

Lege vor jedem Sturm Kohle und Nahrung auf Vorrat an. Im Schneesturm sinkt die Jagdbeute. Gewächshäuser benötigen Wärme und Kohle. Stärke die Hoffnung und teile der Krankenstation Personal zu. Du verlierst, wenn die Hoffnung auf null sinkt, der Unmut 100 % erreicht oder niemand mehr in der Stadt lebt.

Du beginnst mit sechs Bauplätzen rund ums Feuer. Die Dämmstufen 1, 3 und 5 oder Lager aus benachbarten kleinen Feuern erschließen weitere Ringe mit insgesamt bis zu 48 Plätzen. Der Ausbau eines Gebäudetyps gilt für alle Gebäude dieses Typs.

![Im Schneesturm, Tag 9](screenshots/remake/storm.jpg)

## Steuerung

| Tasten | Aktion |
|---|---|
| Linksklick / Rechtsklick | Objekt oder Platz wählen / Auswahl abbrechen |
| `Leertaste`, `1` / `2` / `3` | Pause oder weiter, Tempo ×1 / ×3 / ×8 |
| `WASD`, `Z` / `X`, Mausrad | Bewegen, drehen, zoomen |
| `Pos1` / `Ende` | Zum Feuer / Stadtübersicht |
| `B` · `Q F E R T Y U I O` | Bauen · Kohlebergwerk, Sägewerk, Jagdhütte, Gewächshaus, Werkstatt, Krankenstation, Kapelle, Lagerhaus, Kornspeicher |
| `J` / `K` | Personal einteilen / automatisch verteilen und Bautrupp behalten |
| `G` / `H` / `L` | Feuer anzünden / Wärme und Dämmung / Ausbau und Verteidigung |
| `M` / `N` | Expeditionen / Chronik |
| `C` / `F3` | Einer Person oder einem Bauarbeiter folgen / dem Späher folgen |
| `F1` / `F2` | Sprache, Ton und Steuerung / alle 50 Gebäude- und Feuervarianten ansehen |
| `Tab` / `V` / `Esc` | Seitenleiste einklappen / Anzeigen ausblenden / Fenster schließen oder Menü öffnen |
| `F5` / `F9` | Spielstand manuell speichern / laden |

## Vier Szenarien

- **Wolfsspuren**, Tag 6. Drücke die Leertaste und folge dem Späher zum Bergwerk.
- **Im Schneesturm**, Tag 9. Die Vorräte reichen für vier Ausbaustufen des Feuers. Prüfe, ob die Jagdhütte besetzt ist.
- **Nach dem Sturm**, Tag 16. Fülle in einer Stadt mit 16 belegten Bauplätzen die Vorräte auf.
- **Nordmetropole**, Tag 33. Besichtige 31 Gebäude und das Hauptfeuer, alle auf Stufe V.

## Spielstände und Hilfe

Gib `%LOCALAPPDATA%\frostbound_ue\Saved\SaveGames` in die Adresszeile des Windows-Explorers ein. Die installierte und die portable Version nutzen denselben Ordner. Er entsteht beim ersten Speichern.

`Winter.fbt` ist dein manueller Spielstand (`F5` / `F9`). `WinterAuto.fbt` wird zu Beginn jedes Tages aktualisiert. Wähle im Menü **Letzten Tagesbeginn laden**, um diesen Stand wiederherzustellen. Nach dem Laden pausiert das Spiel.

Beende vor dem Umzug das Spiel und lege eine Sicherungskopie an. Kopiere die **FBT1**-Dateien und die zugehörigen `.fbt.guide`-Dateien, sofern vorhanden. Ohne die passende Datei wird die Stadt ohne Tutorialhinweise geladen. Spielstände mit Bautrupp oder Patrouillen erfordern eine Version, die diese Befehle unterstützt.

Wenn du nichts hörst, drücke `F1`, erhöhe die Gesamtlautstärke und die Lautstärke der Effekte und wähle **Ton testen**. Du solltest eine Glocke hören.

Bei Startproblemen prüfe, ob beide Ordner entpackt sind, und aktualisiere den Grafiktreiber. Die Installationsprogramme für [Microsoft Visual C++ x64](https://aka.ms/vs/17/release/vc_redist.x64.exe) und GameInput liegen in `Engine\Extras\Redist\en-us`. Gib bei einer [Fehlermeldung](https://github.com/birelka/frostbound/issues) die Version, Sprache, den Spieltag und die letzten Schritte an.

## Das Originalspiel

Version 2.0 nutzt Unreal Engine 5.9 für die Grafik und Rust für die Simulation. Der Rust- und Bevy-Code im Hauptverzeichnis gehört zum Original. Für Linux oder LAN-Koop gibt es [Version 0.7.0](https://github.com/birelka/frostbound/releases/tag/v0.7.0). [Anleitung zum Original auf Russisch](README.classic.ru.md) · [Lizenz des Quellcodes](LICENSE).
