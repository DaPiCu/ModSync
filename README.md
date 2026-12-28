<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" alt="ModSync-Logo">
</p>

<h1 align="center">ModSync</h1>

<p align="center"><b>Minecraft-Mods mit einem Klick auf eine andere Version bringen.</b></p>

<p align="center">
  <a href="https://github.com/DaPiCu/ModSync/releases/latest"><img alt="Version" src="https://img.shields.io/github/v/release/DaPiCu/ModSync?style=flat-square&label=Version&color=34d399"></a>
  <a href="https://github.com/DaPiCu/ModSync/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/DaPiCu/ModSync/total?style=flat-square&label=Downloads&color=60a5fa"></a>
  <a href="https://github.com/DaPiCu/ModSync/actions/workflows/build-windows.yml"><img alt="Build" src="https://img.shields.io/github/actions/workflow/status/DaPiCu/ModSync/build-windows.yml?style=flat-square&label=Build"></a>
  <a href="LICENSE"><img alt="Lizenz" src="https://img.shields.io/github/license/DaPiCu/ModSync?style=flat-square&label=Lizenz"></a>
  <img alt="Windows" src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6?style=flat-square&logo=windows&logoColor=white">
  <img alt="Tauri" src="https://img.shields.io/badge/Tauri-2-24C8DB?style=flat-square&logo=tauri&logoColor=white">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-000000?style=flat-square&logo=rust&logoColor=white">
</p>

<p align="center">
  <a href="https://github.com/DaPiCu/ModSync/releases/latest"><img alt="Auf GitHub verfügbar" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/available/github_vector.svg"></a>
  <a href="https://dapicu.com"><img alt="Website" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/documentation/website_vector.svg"></a>
  <a href="https://github.com/DaPiCu"><img alt="Mehr von DaPiCu" height="56" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/social/github-singular_vector.svg"></a>
</p>

<p align="center">
  <img alt="Fabric" height="40" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/supported/fabric_vector.svg">
  <img alt="Quilt" height="40" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/supported/quilt_vector.svg">
  <img alt="NeoForge" height="40" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/supported/neoforge_vector.svg">
  <img alt="Forge" height="40" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/supported/forge_vector.svg">
  <img alt="PC" height="40" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/supported/pc_vector.svg">
  <img alt="React" height="40" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/built-with/react_vector.svg">
  <img alt="TypeScript" height="40" src="https://cdn.jsdelivr.net/npm/@intergrav/devins-badges@3/assets/cozy/built-with/typescript_vector.svg">
</p>

ModSync liest den `mods`-Ordner deiner alten Instanz, sucht jede Mod auf **Modrinth** und **CurseForge** für die neue Minecraft-Version und installiert sie in die neue Instanz. Gibt es eine Mod noch nicht, kann ModSync versuchen, sie selbst zu bauen.

![ModSync](docs/screenshot.png)

## ⬇️ Download

👉 **[Neueste Version unter „Releases“](https://github.com/DaPiCu/ModSync/releases/latest)**: die `ModSync_…_x64-setup.exe` herunterladen und starten.

Updates installierst du einfach über die alte Version drüber. Einstellungen und CurseForge-Key bleiben dabei erhalten.

<details>
<summary><b>Windows warnt beim ersten Start („Der Computer wurde durch Windows geschützt“)</b></summary>

Das passiert, weil ModSync nicht mit einem kostenpflichtigen Zertifikat signiert ist. Klicke auf **Weitere Informationen → Trotzdem ausführen**.

![Windows-SmartScreen-Hinweis](https://drive.dapicu.com/u/aJLTRZ.png)

Zum Prüfen: Jedes Release enthält die SHA-256-Prüfsumme des Installers und einen VirusTotal-Link. Der Installer wird automatisch von GitHub aus genau diesem Quellcode gebaut. [Beispiel: VirusTotal-Scan von Version 0.2.0](https://www.virustotal.com/gui/file/a78ffd754d8d2fb71db17ba45c833dcdb914662eb251f9f9f6b7f3d13caf51c2). 68 von 70 Scannern finden nichts, zwei verhaltensbasierte Scanner schlagen an, wie es bei neuen, unsignierten Programmen häufig vorkommt.

![VirusTotal-Scan von ModSync 0.2.0](docs/virustotal.png)
</details>

## ✨ Was ModSync kann

| | |
|---|---|
| 🔍 **Mods finden** | Erkennt jede Datei per Prüfsumme auf Modrinth und CurseForge und sucht die passende Version für deine Zielversion und deinen Loader. Pflicht-Abhängigkeiten wie Fabric API kommen automatisch mit. |
| ⬇️ **Installieren** | Lädt alles in einen Ordner deiner Wahl. Jede Datei wird geprüft, und nichts wird überschrieben. |
| 🧹 **Doppelte Mods aufräumen** | Liegt eine Mod mehrfach im Ordner (häufige Absturzursache), schlägt ModSync vor, die alte Version in eine Sicherung zu verschieben. |
| 📁 **Weitere Dateien übernehmen** | Einstellungen & Tastenbelegung (`options.txt`), Configs, Server-Liste, Ressourcen- und Shaderpakete, Screenshots, Welten, Schematics, Karten-Daten. Du wählst aus, was mitkommt. |
| 🛠️ **Selbst bauen** *(experimentell)* | Für Mods ohne passende Version: Quellcode holen, Build-Konfiguration anpassen, neu bauen. |

## 🚀 So geht’s

1. **Vorhandene Mods → Wählen:** den `mods`-Ordner der alten Instanz, z. B. `…\PrismLauncher\instances\1.21.11\minecraft\mods`
2. **Zielversion** und **Loader** wählen.
3. **Verfügbarkeit prüfen**
4. Unten den `mods`-Ordner der **neuen** Instanz wählen und **Mods installieren**.
5. Optional: **Weitere Dateien übernehmen …** und **Doppelte prüfen**.

**Bedeutung der Status:**

| Status | Bedeutung |
|---|---|
| Verfügbar | Wird installiert. |
| Bereits passend | Die Datei passt schon zur Zielversion. |
| Manuell laden | Der Autor erlaubt nur den Download über CurseForge. Der Link führt direkt zur Datei. |
| Nicht verfügbar | Die Mod gibt es (noch) nicht für die Zielversion. Hier kannst du „Selbst bauen …“ versuchen. |
| Mod-ID-Treffer | Gefunden über den Namen statt über die Prüfsumme. Kurz prüfen, ob es die richtige Mod ist (nicht vorausgewählt). |

![Weitere Dateien übernehmen](docs/migrate.png)

## 🛠️ Selbst bauen (experimentell)

Bei „Nicht verfügbar“ erscheint **Selbst bauen …**:

1. **Quelle wählen:** Das GitHub-Repo wird automatisch erkannt, und der passende Branch wird vorgeschlagen. Alternativ wählst du einen lokalen Ordner mit dem Quellcode.

   ![Quelle wählen](docs/build-source.png)

2. **Analysieren & anpassen:** ModSync holt die passenden Versionen aus der offiziellen [Fabric-Vorlage](https://github.com/FabricMC/fabric-example-mod) und ändert **nur die Build-Konfiguration**: Gradle, Loom, Loader, Fabric API, Java und `fabric.mod.json`. Vor dem Bauen siehst du jede Änderung.

   ![Plan vor dem Build](docs/build-plan.png)

3. **Bauen:** Bestätigen, dass Code aus dem Projekt ausgeführt werden darf, dann startet der Build mit Live-Log. Fehlt Java, lädt ModSync es auf Wunsch herunter.
4. **Ergebnis:**
   - **Erfolg:** Eine JAR zum Installieren. Sie ist kompiliert, im Spiel aber noch nicht getestet, also erst in einer Test-Instanz ausprobieren.
   - **Fehler:** Eine Liste der Code-Stellen, die für die neue Version angepasst werden müssen.

**Gut geeignet:** kleine Versionssprünge (z. B. 26.1 → 26.3) bei einfachen Mods.

**Nicht automatisch möglich** (wird vorher erkannt und erklärt):
- Mods mit Yarn-Namen, die auf 26.x sollen
- Multiloader-Projekte (Architectury)
- Rückportierungen von 26.x auf 1.x

Selbst gebaute Mods sind nur für den eigenen Gebrauch, nicht zum Weiterverbreiten.

Als Alternative gibt es den Reiter **„Versionssperre aufheben“**. Er installiert die unveränderte JAR und erlaubt sie per offiziellem Fabric-Override für die neue Version. Das klappt nur bei kleinen Sprüngen und ist Glückssache.

## 🔑 CurseForge einrichten (optional)

Modrinth funktioniert ohne Anmeldung. Für CurseForge brauchst du einen kostenlosen API-Key von [console.curseforge.com](https://console.curseforge.com/). Trag ihn in ModSync oben rechts ein. Er wird im Windows-Anmeldeinformationsspeicher abgelegt.

## ❓ Häufige Probleme

| Problem | Lösung |
|---|---|
| Spiel stürzt nach dem Update ab | Zuerst **Doppelte prüfen**. Danach den Crash-Log ansehen: Oft passt eine einzelne Mod nicht zur neuen Fabric API. |
| „Keine Verbindung zu Modrinth“ | Internet oder Firewall prüfen. |
| „CurseForge lehnt den API-Key ab“ | Key in der CurseForge-Konsole prüfen. Neue Keys müssen manchmal erst freigeschaltet werden. |
| Selbst bauen: „Could not resolve …“ | Eine Abhängigkeit (z. B. Mod Menu, YACL) gibt es für die Zielversion nicht. Deren Version in der Arbeitskopie (`gradle.properties`) anpassen. |
| Selbst bauen: „cannot find symbol“ | Der Code nutzt Minecraft-Funktionen, die es nicht mehr gibt, und muss von Hand angepasst werden. |
| Etwas rückgängig machen | Ersetzte Configs und aufgeräumte Mods liegen in `.modsync-backup` neben dem `mods`-Ordner. |

## 👨‍💻 Für Entwickler

ModSync ist eine [Tauri](https://tauri.app)-App: React/TypeScript-Oberfläche (`src/`), Rust-Backend (`src-tauri/`).

```powershell
npm install
npm run tauri dev      # Entwicklungsmodus
npm run tauri build    # Installer bauen → src-tauri\target\release\bundle\nsis\
cargo test --manifest-path src-tauri/Cargo.toml
```

Dafür brauchst du [Node.js](https://nodejs.org), [Rust](https://rustup.rs) und die [C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) („Desktopentwicklung mit C++“).

**Release erstellen:** Einen Tag pushen (`git tag v0.4.0 && git push origin v0.4.0`). GitHub Actions baut den Installer und legt das Release mit Prüfsumme automatisch an.

## 📄 Lizenz

[MIT](LICENSE) © DaPiCu · [dapicu.com](https://dapicu.com)
