import { useEffect, useMemo, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { api, errorText, formatSize, type ConflictMode, type CopyResult, type ExtrasScan, type Progress } from "./api";

interface Props {
  sourceDir: string;
  targetDir: string;
  onClose: () => void;
  onDone: (message: string) => void;
}

export default function MigrateDialog({ sourceDir, targetDir, onClose, onDone }: Props) {
  const [scan, setScan] = useState<ExtrasScan | null>(null);
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const [mode, setMode] = useState<ConflictMode>("skip");
  const [showOther, setShowOther] = useState(false);
  const [busy, setBusy] = useState(false);
  const [progress, setProgress] = useState<Progress | null>(null);
  const [result, setResult] = useState<CopyResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const resultRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (result) resultRef.current?.scrollIntoView({ behavior: "smooth", block: "nearest" });
  }, [result]);

  useEffect(() => {
    api
      .migrateScan(sourceDir, targetDir)
      .then((s) => {
        setScan(s);
        setSelected(new Set(s.items.filter((i) => i.defaultSelected).map((i) => i.id)));
      })
      .catch((e) => setError(errorText(e)));
    const un = listen<Progress>("progress", (e) => {
      if (e.payload.phase === "migrate") setProgress(e.payload);
    });
    return () => {
      un.then((f) => f());
    };
  }, [sourceDir, targetDir]);

  const known = scan?.items.filter((i) => !i.other) ?? [];
  const others = scan?.items.filter((i) => i.other) ?? [];
  const chosen = useMemo(() => scan?.items.filter((i) => selected.has(i.id)) ?? [], [scan, selected]);
  const totalFiles = chosen.reduce((a, i) => a + i.files, 0);
  const totalBytes = chosen.reduce((a, i) => a + i.bytes, 0);
  const totalConflicts = chosen.reduce((a, i) => a + i.conflicts, 0);
  const othersSelected = others.filter((o) => selected.has(o.id)).length;

  function toggle(id: string) {
    const n = new Set(selected);
    if (n.has(id)) n.delete(id);
    else n.add(id);
    setSelected(n);
  }

  async function run() {
    setBusy(true);
    setError(null);
    setProgress(null);
    try {
      const r = await api.migrateCopy(sourceDir, targetDir, [...selected], mode);
      setResult(r);
      if (!r.cancelled) {
        onDone(
          `Weitere Dateien übernommen: ${r.copied} kopiert` +
            (r.overwritten ? `, ${r.overwritten} ersetzt` : "") +
            (r.skipped ? `, ${r.skipped} übersprungen` : "") +
            (r.failed.length ? `, ${r.failed.length} fehlgeschlagen` : "") +
            ".",
        );
      }
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
      setProgress(null);
    }
  }

  const Item = ({ id }: { id: string }) => {
    const i = scan!.items.find((x) => x.id === id)!;
    return (
      <label className={`mig-item ${selected.has(i.id) ? "on" : ""}`}>
        <input type="checkbox" checked={selected.has(i.id)} disabled={busy || !!result} onChange={() => toggle(i.id)} />
        <div className="mig-text">
          <div className="mig-title">
            {i.label}
            {i.conflicts > 0 && (
              <span className="tag warn" title="So viele Dateien gibt es im Ziel schon">
                {i.conflicts} schon vorhanden
              </span>
            )}
          </div>
          <div className="mod-sub">{i.description}</div>
          {i.warning && selected.has(i.id) && <div className="hint warn">{i.warning}</div>}
        </div>
        <div className="mig-size">
          {i.files === 1 ? "1 Datei" : `${i.files.toLocaleString("de-DE")} Dateien`}
          <br />
          {formatSize(i.bytes) || "0 KB"}
        </div>
      </label>
    );
  };

  return (
    <div className="modal-backdrop" onMouseDown={() => !busy && onClose()}>
      <div className="modal wide" onMouseDown={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <div>
            <h2>Weitere Dateien übernehmen</h2>
            <p className="muted small-text">Von der alten in die neue Instanz kopieren – die alte bleibt unverändert.</p>
          </div>
          <button className="x" onClick={onClose} disabled={busy} aria-label="Schließen">
            ×
          </button>
        </div>

        {error && (
          <div className="banner error">
            <span>{error}</span>
          </div>
        )}

        {!scan && !error && (
          <p className="muted">
            <span className="spinner inline" /> Instanz wird durchsucht …
          </p>
        )}

        {scan && (
          <div className="dialog-body">
            <div className="facts">
              <div className="fact">
                <span>Von</span>
                <span title={scan.sourceRoot}>{scan.sourceRoot}</span>
              </div>
              <div className="fact">
                <span>Nach</span>
                <span title={scan.targetRoot}>{scan.targetRoot}</span>
              </div>
            </div>
            {scan.notes.map((n) => (
              <div key={n} className="banner warn">
                <span>{n}</span>
              </div>
            ))}

            {scan.items.length === 0 ? (
              <p className="muted">In der alten Instanz wurde nichts zum Übernehmen gefunden.</p>
            ) : (
              <>
                <div className="mig-list">
                  {known.map((i) => (
                    <Item key={i.id} id={i.id} />
                  ))}
                </div>
                {others.length > 0 && (
                  <div className="mig-list">
                    <button className="mig-toggle" onClick={() => setShowOther(!showOther)}>
                      {showOther ? "▾" : "▸"} Weitere Ordner & Dateien ({others.length})
                      {othersSelected > 0 && <span className="tag dep">{othersSelected} ausgewählt</span>}
                    </button>
                    {showOther && others.map((i) => <Item key={i.id} id={i.id} />)}
                  </div>
                )}

                <div className="field">
                  <span>Wenn eine Datei im Ziel schon existiert</span>
                  <div className="segmented two wide-seg">
                    <button className={mode === "skip" ? "active" : ""} disabled={busy || !!result} onClick={() => setMode("skip")}>
                      Vorhandene behalten
                    </button>
                    <button className={mode === "overwrite" ? "active" : ""} disabled={busy || !!result} onClick={() => setMode("overwrite")}>
                      Überschreiben (mit Sicherung)
                    </button>
                  </div>
                  {mode === "overwrite" && (
                    <p className="hint">
                      Ersetzte Dateien werden vorher nach <code>.modsync-backup</code> in der neuen Instanz gesichert.
                    </p>
                  )}
                </div>
              </>
            )}

            {busy && (
              <div className="progress-card">
                <div className="progress-text">
                  <span className="spinner" />
                  <span className="ellipsis">
                    {progress ? `${progress.done}/${progress.total} – ${progress.label}` : "Wird kopiert …"}
                  </span>
                  <button className="btn small ghost" onClick={() => api.cancel()}>
                    Abbrechen
                  </button>
                </div>
                <div className="bar">
                  <div
                    className={`fill ${progress ? "" : "indeterminate"}`}
                    style={progress && progress.total ? { width: `${(progress.done / progress.total) * 100}%` } : undefined}
                  />
                </div>
              </div>
            )}

            {result && (
              <div ref={resultRef} className={`result ${result.failed.length ? "bad" : "ok"}`}>
                <h3>{result.cancelled ? "Abgebrochen" : "Fertig"}</h3>
                <p>
                  {result.copied} kopiert
                  {result.overwritten ? ` · ${result.overwritten} ersetzt` : ""}
                  {result.skipped ? ` · ${result.skipped} übersprungen` : ""} · {formatSize(result.bytes) || "0 KB"}
                </p>
                {result.backupDir && <p className="mono small-text">Sicherung: {result.backupDir}</p>}
                {result.failed.length > 0 && (
                  <div className="errlist">
                    <div className="changes-head">{result.failed.length} Fehler</div>
                    {result.failed.slice(0, 30).map((f) => (
                      <div key={f} className="err">
                        <span>{f}</span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            )}

            <div className="modal-actions">
              {!result && scan.items.length > 0 && (
                <span className="muted">
                  {totalFiles.toLocaleString("de-DE")} Dateien · {formatSize(totalBytes) || "0 KB"}
                  {totalConflicts > 0 && mode === "skip" ? ` · ${totalConflicts} bleiben unverändert` : ""}
                  {totalConflicts > 0 && mode === "overwrite" ? ` · ${totalConflicts} werden ersetzt` : ""}
                </span>
              )}
              <div className="spacer" />
              {result ? (
                <>
                  <button className="btn ghost" onClick={() => api.openFolder(scan.targetRoot).catch(() => {})}>
                    Neue Instanz öffnen
                  </button>
                  <button className="btn primary" onClick={onClose}>
                    Fertig
                  </button>
                </>
              ) : (
                <button className="btn primary" disabled={busy || selected.size === 0} onClick={run}>
                  Übernehmen
                </button>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
