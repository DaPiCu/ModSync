import { useEffect, useState } from "react";
import { api, errorText, formatSize, type CleanupResult, type DupGroup } from "./api";

interface Props {
  dir: string;
  /** Gerade installierte Dateien – werden bevorzugt behalten */
  prefer: string[];
  /** Vorab geladene Gruppen (z. B. direkt nach der Installation) */
  initial?: DupGroup[];
  onClose: () => void;
  onDone: (message: string) => void;
}

export default function DuplicatesDialog({ dir, prefer, initial, onClose, onDone }: Props) {
  const [groups, setGroups] = useState<DupGroup[] | null>(initial ?? null);
  const [remove, setRemove] = useState<Set<string>>(new Set());
  const [busy, setBusy] = useState(false);
  const [result, setResult] = useState<CleanupResult | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (initial) {
      preselect(initial);
      return;
    }
    api
      .duplicatesFind(dir, prefer)
      .then((g) => {
        setGroups(g);
        preselect(g);
      })
      .catch((e) => setError(errorText(e)));
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  function preselect(g: DupGroup[]) {
    setRemove(new Set(g.flatMap((x) => x.files.filter((f) => !f.keep).map((f) => f.fileName))));
  }

  function toggle(f: string) {
    const n = new Set(remove);
    if (n.has(f)) n.delete(f);
    else n.add(f);
    setRemove(n);
  }

  async function run() {
    setBusy(true);
    setError(null);
    try {
      const r = await api.duplicatesRemove(dir, [...remove]);
      setResult(r);
      onDone(`${r.moved.length} doppelte Mod-Datei${r.moved.length === 1 ? "" : "en"} in die Sicherung verschoben.`);
    } catch (e) {
      setError(errorText(e));
    } finally {
      setBusy(false);
    }
  }

  const allRemoved = groups?.some((g) => g.files.every((f) => remove.has(f.fileName)));

  return (
    <div className="modal-backdrop" onMouseDown={() => !busy && onClose()}>
      <div className="modal wide" onMouseDown={(e) => e.stopPropagation()}>
        <div className="modal-head">
          <div>
            <h2>Doppelte Mods</h2>
            <p className="muted small-text">
              Dieselbe Mod liegt mehrfach im Ordner – das führt oft zu Abstürzen.
            </p>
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

        {!groups && !error && (
          <p className="muted">
            <span className="spinner inline" /> Ordner wird geprüft …
          </p>
        )}

        {groups && (
          <div className="dialog-body">
            {groups.length === 0 ? (
              <div className="result ok">
                <h3>Keine Duplikate</h3>
                <p>Jede Mod liegt nur einmal im Ordner.</p>
              </div>
            ) : (
              <>
                <p className="muted">
                  Vorausgewählt sind jeweils die älteren Versionen. Sie werden nicht gelöscht, sondern nach{" "}
                  <code>.modsync-backup</code> neben dem mods-Ordner verschoben.
                </p>
                {groups.map((g) => (
                  <div key={g.modId} className="mig-list">
                    <div className="changes-head">
                      {g.name} <span className="muted">({g.modId})</span>
                    </div>
                    {g.files.map((f) => (
                      <label key={f.fileName} className={`mig-item ${remove.has(f.fileName) ? "" : "on"}`}>
                        <input
                          type="checkbox"
                          checked={remove.has(f.fileName)}
                          disabled={busy || !!result}
                          onChange={() => toggle(f.fileName)}
                        />
                        <div className="mig-text">
                          <div className="mig-title">
                            {f.version ?? "Version unbekannt"}
                            {f.keep && <span className="tag dep">behalten</span>}
                            {f.disabled && <span className="tag warn">deaktiviert</span>}
                            {prefer.includes(f.fileName) && <span className="tag dep">gerade installiert</span>}
                          </div>
                          <div className="mod-sub">{f.fileName}</div>
                        </div>
                        <div className="mig-size">
                          {formatSize(f.size)}
                          <br />
                          {new Date(f.modified * 1000).toLocaleDateString("de-DE")}
                        </div>
                      </label>
                    ))}
                  </div>
                ))}
                {allRemoved && (
                  <div className="banner warn">
                    <span>Bei mindestens einer Mod sind alle Dateien ausgewählt – sie wäre danach ganz weg.</span>
                  </div>
                )}
              </>
            )}

            {result && (
              <div className={`result ${result.failed.length ? "bad" : "ok"}`}>
                <h3>{result.moved.length} verschoben</h3>
                <p className="mono small-text">Sicherung: {result.backupDir}</p>
                {result.failed.map((f) => (
                  <p key={f} className="hint bad">
                    {f}
                  </p>
                ))}
              </div>
            )}

            <div className="modal-actions">
              <div className="spacer" />
              {result || groups.length === 0 ? (
                <button className="btn primary" onClick={onClose}>
                  Fertig
                </button>
              ) : (
                <>
                  <button className="btn ghost" onClick={onClose} disabled={busy}>
                    Später
                  </button>
                  <button className="btn primary" disabled={busy || remove.size === 0} onClick={run}>
                    {remove.size === 1 ? "1 Datei aufräumen" : `${remove.size} Dateien aufräumen`}
                  </button>
                </>
              )}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
