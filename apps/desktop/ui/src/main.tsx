import { useEffect, useRef, useState } from "react";
import type { FormEvent, ReactNode } from "react";
import { createRoot } from "react-dom/client";
import {
  Activity, Archive, ArrowDownUp, ArrowLeft, ArrowRight, Box, Check, ChevronRight, CircleAlert,
  Command, Copy, Cpu, Grid2X2, Layers3, LayoutList, Monitor, Orbit, PanelTop, Pencil,
  Play, Plus, RefreshCw, Search, Settings2, Shield, Square, X,
} from "lucide-react";

import { call, errorMessage } from "./native";
import { engineLabel, selectProfiles, stateLabel } from "./model";
import type { Doctor, Engine, EngineInfo, Filter, Preferences, Profile, ProfileInput, Sort, Theme, View } from "./model";
import "./style.css";

const sections = [
  { name: "Profiles", icon: Layers3 },
  { name: "Browser engines", icon: Cpu },
  { name: "Diagnostics", icon: Activity },
  { name: "Settings", icon: Settings2 },
] as const;
type Section = typeof sections[number]["name"];
const filters: { key: Filter; label: string }[] = [
  { key: "current", label: "All profiles" }, { key: "running", label: "Running" }, { key: "archived", label: "Archived" },
];
const themes: [Theme, string][] = [
  ["dark", "Dark"], ["light", "Light"], ["system", "System"], ["amoled", "AMOLED"],
  ["catppuccin", "Catppuccin"], ["tokyo", "Tokyo Night"],
];

function Modal({ title, close, children }: { title: string; close: () => void; children: ReactNode }) {
  const element = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const dialog = element.current;
    dialog?.showModal();
    return () => dialog?.close();
  }, []);
  return <dialog ref={element} aria-label={title} onCancel={(event) => { event.preventDefault(); close(); }}>
    <header className="modal-header"><h2>{title}</h2><button className="icon-button" aria-label="Close" onClick={close}><X size={17} /></button></header>
    {children}
  </dialog>;
}

function EngineMark({ engine }: { engine: Engine }) {
  return <span className={`engine-mark ${engine}`} aria-hidden="true">{engine === "chromium" ? <Orbit size={17} /> : <span>ƒ</span>}</span>;
}

function Editor({ profile, engines, close, saved }: {
  profile: Profile | null; engines: EngineInfo[]; close: () => void; saved: () => void;
}) {
  const initial: ProfileInput = profile ?? { name: "", description: "", engine: engines.find((engine) => engine.available)?.engine ?? "chromium" };
  const [input, setInput] = useState<ProfileInput>({ name: initial.name, description: initial.description, engine: initial.engine });
  const [pending, setPending] = useState(false);
  const [error, setError] = useState("");
  const dirty = input.name !== initial.name || input.description !== initial.description || input.engine !== initial.engine;
  const engineFixed = profile != null && profile.last_launch != null;

  function tryClose() {
    if (!pending && (!dirty || window.confirm("Discard unsaved changes?"))) close();
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    setError("");
    setPending(true);
    try {
      if (profile) await call("update", { id: profile.id, input });
      else await call("create", { input });
      saved();
    } catch (error) {
      setError(errorMessage(error));
    } finally {
      setPending(false);
    }
  }

  return <Modal title={profile ? "Edit profile" : "New profile"} close={tryClose}>
    <form className="editor" onSubmit={(event) => void save(event)}>
      <label>Name<input autoFocus required maxLength={80} value={input.name} placeholder="e.g. Work research"
        onChange={(event) => setInput({ ...input, name: event.target.value })} /></label>
      <label>Description <span className="optional">Optional</span>
        <textarea maxLength={1000} rows={3} value={input.description} placeholder="What will you use this profile for?"
          onChange={(event) => setInput({ ...input, description: event.target.value })} />
      </label>
      <fieldset disabled={engineFixed || pending}><legend>Browser engine</legend><div className="engine-options">
        {(["chromium", "firefox"] as const).map((engine) => <label className="engine-option" key={engine}>
          <input type="radio" name="engine" checked={input.engine === engine} onChange={() => setInput({ ...input, engine })} />
          <EngineMark engine={engine} /><span>{engineLabel[engine]}
            <small>{engines.find((item) => item.engine === engine)?.available ? "Detected" : engines.length ? "Unavailable" : "Availability unknown"}</small>
          </span>
        </label>)}
      </div></fieldset>
      <p className="form-note"><Shield size={15} />{engineFixed ? "The engine is fixed after the first launch." : "Each profile uses its own browser data directory."}</p>
      {error && <p className="error-message" role="alert">{error}</p>}
      <footer className="modal-actions"><button type="button" onClick={tryClose} disabled={pending}>Cancel</button>
        <button type="submit" className="primary" disabled={pending}>{pending ? "Saving…" : profile ? "Save changes" : "Create profile"}</button>
      </footer>
    </form>
  </Modal>;
}

function App() {
  const [section, setSection] = useState<Section>("Profiles");
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [engines, setEngines] = useState<EngineInfo[]>([]);
  const [doctor, setDoctor] = useState<Doctor | null>(null);
  const [preferences, setPreferences] = useState<Preferences>({ theme: "dark", view: "table" });
  const [filter, setFilter] = useState<Filter>("current");
  const [sort, setSort] = useState<Sort>("recent");
  const [query, setQuery] = useState("");
  const [savingPreferences, setSavingPreferences] = useState(false);
  const [palette, setPalette] = useState(false);
  const [paletteQuery, setPaletteQuery] = useState("");
  const [editor, setEditor] = useState<{ profile: Profile | null } | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [diagnosing, setDiagnosing] = useState(false);
  const [loading, setLoading] = useState(true);
  const [failure, setFailure] = useState("");
  const [notice, setNotice] = useState<{ text: string; error: boolean } | null>(null);
  const search = useRef<HTMLInputElement>(null);
  const refreshSequence = useRef(0);
  const scrollPanel = useRef<HTMLElement>(null);
  const commandList = useRef<HTMLDivElement>(null);
  const commandSearch = useRef<HTMLInputElement>(null);

  async function refresh() {
    const sequence = ++refreshSequence.current;
    try {
      const result = await call("list", {});
      if (sequence === refreshSequence.current) {
        setProfiles(result);
        setFailure("");
      }
    } catch (error) {
      if (sequence === refreshSequence.current) setFailure(errorMessage(error));
    } finally {
      if (sequence === refreshSequence.current) setLoading(false);
    }
  }

  function refreshEngines() {
    void call("engines", {}).then(setEngines).catch((error) => setNotice({ text: errorMessage(error), error: true }));
  }

  useEffect(() => {
    void refresh();
    refreshEngines();
    void call("preferences", {}).then(setPreferences).catch((error) => setNotice({ text: errorMessage(error), error: true }));
    const timer = window.setInterval(() => { if (!document.hidden) void refresh(); }, 2500);
    return () => window.clearInterval(timer);
  }, []);

  useEffect(() => { document.documentElement.dataset.theme = preferences.theme; }, [preferences.theme]);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === "k" && !editor) {
        event.preventDefault();
        setPaletteQuery("");
        setPalette((open) => !open);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [editor]);

  async function diagnose() {
    setDiagnosing(true);
    try { setDoctor(await call("doctor", {})); }
    catch (error) { setNotice({ text: errorMessage(error), error: true }); }
    finally { setDiagnosing(false); }
  }

  function navigate(target: Section) {
    setSection(target);
    setPalette(false);
    scrollPanel.current?.scrollTo(0, 0);
    if (target === "Diagnostics") void diagnose();
    if (target === "Browser engines") refreshEngines();
  }

  async function changePreferences(next: Preferences) {
    if (savingPreferences) return;
    setSavingPreferences(true);
    const previous = preferences;
    setPreferences(next);
    try { await call("save_preferences", { preferences: next }); }
    catch (error) {
      setPreferences(previous);
      setNotice({ text: errorMessage(error), error: true });
    } finally { setSavingPreferences(false); }
  }

  async function act(profile: Profile, action: "start" | "stop" | "clone" | "archive") {
    setBusy(profile.id);
    setNotice(null);
    try {
      if (action === "archive") await call(action, { id: profile.id, archived: !profile.archived });
      else await call(action, { id: profile.id });
      if (action === "clone") setNotice({ text: "Profile configuration copied.", error: false });
      if (action === "archive") setNotice({ text: profile.archived ? "Profile restored." : "Profile archived.", error: false });
    } catch (error) {
      setNotice({ text: errorMessage(error), error: true });
    } finally {
      await refresh();
      setBusy(null);
    }
  }

  const current = profiles.filter((profile) => !profile.archived);
  const running = current.filter((profile) => profile.state === "running").length;
  const countAvailable = engines.filter((engine) => engine.available).length;
  const visible = selectProfiles(profiles, filter, query, sort);
  const add = () => { setPalette(false); setEditor({ profile: null }); };

  function actions(profile: Profile) {
    const transitioning = profile.state === "starting" || profile.state === "stopping" || profile.state === "unknown";
    const active = profile.state === "running";
    return <div className="row-actions">
      {!profile.archived && <button className={active ? "run-action running-action" : "run-action"} disabled={busy !== null || transitioning}
        onClick={() => void act(profile, active ? "stop" : "start")}>
        {active ? <Square size={12} /> : <Play size={13} />}{active ? "Stop" : "Launch"}
      </button>}
      {!profile.archived && <button className="icon-button" aria-label={`Edit ${profile.name}`} title="Edit profile"
        disabled={profile.state !== "stopped" || busy !== null} onClick={() => setEditor({ profile })}><Pencil size={14} /></button>}
      <button className="icon-button" aria-label={`Copy ${profile.name}`} title="Copy configuration"
        disabled={busy !== null} onClick={() => void act(profile, "clone")}><Copy size={14} /></button>
      <button className="icon-button" aria-label={`${profile.archived ? "Restore" : "Archive"} ${profile.name}`}
        title={profile.archived ? "Restore profile" : "Archive profile"} disabled={profile.state !== "stopped" || busy !== null}
        onClick={() => void act(profile, "archive")}>{profile.archived ? <ArrowLeft size={15} /> : <Archive size={15} />}</button>
    </div>;
  }

  function profileName(profile: Profile) {
    return <div className="profile-name"><span className="profile-monogram" aria-hidden="true">{Array.from(profile.name)[0]?.toUpperCase()}</span>
      <span><strong>{profile.name}</strong>{profile.description && <small>{profile.description}</small>}
        {profile.last_error && <small className="profile-error" title={profile.last_error}>{profile.last_error}</small>}</span>
    </div>;
  }

  function status(profile: Profile) {
    return <span className={`status ${profile.state}`}><i />{stateLabel[profile.state]}</span>;
  }

  function lastLaunch(profile: Profile) {
    return profile.last_launch ? <time dateTime={new Date(profile.last_launch * 1000).toISOString()}>
      {new Date(profile.last_launch * 1000).toLocaleString(undefined, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" })}
    </time> : "Never";
  }

  const commands = [
    { label: "New profile", icon: Plus, run: add },
    ...sections.map((item) => ({ label: item.name, icon: item.icon, run: () => navigate(item.name) })),
    { label: "Switch light / dark theme", icon: Monitor, run: () => { setPalette(false); void changePreferences({ ...preferences, theme: preferences.theme === "light" ? "dark" : "light" }); } },
    ...current.flatMap((profile) => profile.state === "stopped" || profile.state === "running" ? [{
      label: `${profile.state === "running" ? "Stop" : "Launch"} ${profile.name}`,
      icon: profile.state === "running" ? Square : Play,
      run: () => { setPalette(false); if (busy === null) void act(profile, profile.state === "running" ? "stop" : "start"); },
    }] : []),
  ].filter((item) => item.label.toLowerCase().includes(paletteQuery.trim().toLowerCase()));

  return <div className="shell">
    <aside className="sidebar">
      <div className="brand"><span className="brand-mark"><Box size={21} strokeWidth={1.65} /></span><div><strong>VOID</strong><small>Sandbox manager</small></div></div>
      <button className="quick-search" aria-label="Quick actions" onClick={() => { setPaletteQuery(""); setPalette(true); }}><Search size={15} /><span>Quick actions</span><kbd>Ctrl K</kbd></button>
      <nav aria-label="Workspace">{sections.map(({ name, icon: Icon }) => <button key={name} className={`nav-item ${section === name ? "selected" : ""}`}
        aria-label={name} aria-current={section === name ? "page" : undefined} onClick={() => navigate(name)}><Icon size={17} strokeWidth={1.7} /><span>{name}</span>
        {section === name && <ChevronRight size={13} className="nav-arrow" />}</button>)}</nav>
      <div className="sidebar-foot"><span className="local-icon"><Monitor size={16} /></span><span><strong>Local workspace</strong><small>On this device</small></span></div>
    </aside>
    <main className="main" ref={scrollPanel}>
      <div className="breadcrumb"><span>Workspace</span><ChevronRight size={13} /><strong>{section}</strong>
        <button className="icon-button breadcrumb-command" aria-label="Quick actions" onClick={() => { setPaletteQuery(""); setPalette(true); }}><Command size={16} /></button>
      </div>
      <div className="workspace">
      {section === "Profiles" && <>
        <header className="page-header"><div><h1>Profiles</h1><p>Independent browser environments on this device.</p></div>
          <button className="primary" onClick={add}><Plus size={17} /> New profile</button></header>
        <div className="summary" aria-label="Workspace summary">
          <div><span className="metric-icon"><Layers3 size={17} /></span><div><span>Saved profiles</span><strong>{loading || failure ? "—" : current.length}</strong></div></div>
          <div><span className="metric-icon activity"><Activity size={17} /></span><div><span>Running sessions</span><strong>{loading || failure ? "—" : running}</strong></div></div>
          <div><span className="metric-icon"><Cpu size={17} /></span><div><span>Detected engines</span><strong>{engines.length ? countAvailable : "—"}</strong></div>
            <button className="icon-button metric-link" aria-label="View browser engines" onClick={() => navigate("Browser engines")}><ArrowRight size={16} /></button></div>
        </div>
        <section className="profile-panel" aria-label="Profiles">
          <div className="panel-top"><div className="filters" aria-label="Filter profiles">{filters.map(({ key, label }) => <button
            key={key} aria-pressed={filter === key} onClick={() => setFilter(key)}>{label}{key === "current" && !loading && !failure && <span>{current.length}</span>}</button>)}</div></div>
          <div className="toolbar"><label className="search-field"><Search size={16} /><input ref={search} aria-label="Search profiles" value={query}
            onChange={(event) => setQuery(event.target.value)} placeholder="Search profiles…" />{query && <button className="icon-button"
              aria-label="Clear search" onClick={() => { setQuery(""); search.current?.focus(); }}><X size={14} /></button>}</label>
            <button className="sort-button" onClick={() => setSort(sort === "name" ? "recent" : "name")} aria-label="Change profile sort"><ArrowDownUp size={14} /><span>{sort === "name" ? "Name" : "Recent"}</span></button>
            <div className="view-toggle" aria-label="Profile layout">{([["table", LayoutList], ["grid", Grid2X2]] as const).map(([view, Icon]) => <button
              className="icon-button" key={view} aria-label={`${view} view`} aria-pressed={preferences.view === view} disabled={savingPreferences}
              onClick={() => void changePreferences({ ...preferences, view })}><Icon size={16} /></button>)}</div>
          </div>
          {loading ? <div className="empty" role="status">Loading profiles…</div> : failure ?
            <div className="empty"><CircleAlert size={26} /><h2>Couldn’t load profiles</h2><p role="alert">{failure}</p>
              <button onClick={() => void refresh()}><RefreshCw size={15} /> Retry</button></div> : visible.length === 0 ?
            <div className="empty">
              <div className="empty-art" aria-hidden="true"><div className="back-window" /><div className="front-window"><span /><PanelTop size={25} strokeWidth={1.3} /></div></div>
              <h2>{query ? "No matching profiles" : filter === "running" ? "No running profiles" : filter === "archived" ? "No archived profiles" : "Create your first profile"}</h2>
              <p>{query ? "Try another name or browser engine." : filter === "running" ? "Launch a saved profile to see it here." :
                filter === "archived" ? "Profiles you archive can be restored here." : "Choose a browser engine and keep its session, cookies and history in a separate profile."}</p>
              {filter === "current" && !query && <button onClick={add}><Plus size={16} /> New profile</button>}
            </div> : preferences.view === "table" ?
              <div className="table-scroll"><table><thead><tr><th>Profile</th><th>Engine</th><th>Status</th><th>Last launch</th><th className="actions-heading">Actions</th></tr></thead>
                <tbody>{visible.map((profile) => <tr key={profile.id}><td>{profileName(profile)}</td>
                  <td><span className="engine-label"><EngineMark engine={profile.engine} />{engineLabel[profile.engine]}</span></td>
                  <td>{status(profile)}</td><td className="muted">{lastLaunch(profile)}</td><td>{actions(profile)}</td></tr>)}</tbody>
              </table></div> :
              <div className="profile-grid">{visible.map((profile) => <article key={profile.id}>{profileName(profile)}
                <div className="grid-meta"><span className="engine-label"><EngineMark engine={profile.engine} />{engineLabel[profile.engine]}</span>{status(profile)}</div>
                <p className="muted">Last launch · {lastLaunch(profile)}</p>{actions(profile)}</article>)}</div>}
          <footer className="panel-foot"><span>{failure || loading ? "Profiles" : `${visible.length} ${visible.length === 1 ? "profile" : "profiles"}`}</span><span><Shield size={14} /> Profile data isolation</span></footer>
        </section>
      </>}
      {section === "Browser engines" && <>
        <header className="page-header"><div><h1>Browser engines</h1><p>Installed browsers available to your local profiles.</p></div>
          <button onClick={refreshEngines}><RefreshCw size={15} /> Refresh</button></header>
        <section className="secondary-panel" aria-label="Engine inventory">
          {!engines.length && <p className="muted">Engine inventory unavailable. Refresh to check again.</p>}
          {engines.map(({ engine, available }) => <div className="detail-row" key={engine}><EngineMark engine={engine} /><div><strong>{engineLabel[engine]}</strong>
            <p>{available ? "Supports a separate data directory and a managed session." : `Install ${engineLabel[engine]} to launch its profiles.`}</p></div>
            <span className={`status ${available ? "running" : "stopped"}`}><i />{available ? "Detected" : "Unavailable"}</span></div>)}
        </section>
      </>}
      {section === "Diagnostics" && <>
        <header className="page-header"><div><h1>Diagnostics</h1><p>Inspect the local runtime and profile database.</p></div>
          <button onClick={() => void diagnose()} disabled={diagnosing}><RefreshCw size={15} /> {diagnosing ? "Checking…" : "Run checks"}</button></header>
        <section className="secondary-panel" aria-label="Diagnostic results">
          {doctor ? <dl className="diagnostic-list">{[
            ["Application", `VOID ${doctor.version}`], ["Platform", `${doctor.platform} / ${doctor.architecture}`],
            ["SQLite integrity", doctor.sqlite ? "Passed" : "Check failed"], ["Wayland environment", doctor.wayland ? "Present" : "Absent"],
            ["X11 environment", doctor.x11 ? "Present" : "Absent"], ["Isolation", "Profile data and managed processes"],
            ["Network route", "Host network"], ...doctor.engines.map((engine) => [engineLabel[engine.engine], engine.available ? "Detected" : "Unavailable"]),
          ].map(([key, value]) => <div key={key}><dt>{key}</dt><dd>{value}</dd></div>)}</dl> :
            <p className="muted" role="status">{diagnosing ? "Checking the local workspace…" : "Run checks to inspect your workspace."}</p>}
          {profiles.some((profile) => profile.last_error) && <div className="diagnostic-errors"><h2>Recent browser errors</h2>
            {profiles.filter((profile) => profile.last_error).map((profile) => <p key={profile.id}><strong>{profile.name}</strong> {profile.last_error}</p>)}</div>}
        </section>
      </>}
      {section === "Settings" && <>
        <header className="page-header"><div><h1>Settings</h1><p>Adjust how VOID displays your workspace.</p></div></header>
        <section className="secondary-panel" aria-label="Appearance">
          <label className="detail-row"><div><strong>Appearance</strong><p>Choose a color theme for the manager.</p></div>
            <select disabled={savingPreferences} value={preferences.theme} onChange={(event) => void changePreferences({ ...preferences, theme: event.target.value as Theme })}>
              {themes.map(([key, label]) => <option key={key} value={key}>{label}</option>)}</select></label>
          <label className="detail-row"><div><strong>Profile layout</strong><p>Choose how saved profiles are displayed.</p></div>
            <select disabled={savingPreferences} value={preferences.view} onChange={(event) => void changePreferences({ ...preferences, view: event.target.value as View })}>
              <option value="table">Table</option><option value="grid">Grid</option></select></label>
        </section>
      </>}
      </div>
    </main>
    {notice && <div className={`notice ${notice.error ? "error-message" : ""}`} role={notice.error ? "alert" : "status"}>
      {notice.error ? <CircleAlert size={17} /> : <Check size={17} />}<span>{notice.text}</span>
      <button className="icon-button" aria-label="Dismiss message" onClick={() => setNotice(null)}><X size={16} /></button>
    </div>}
    {editor && <Editor profile={editor.profile} engines={engines} close={() => setEditor(null)} saved={() => {
      setEditor(null); if (!editor.profile) { setSection("Profiles"); setFilter("current"); setQuery(""); }
      void refresh();
    }} />}
    {palette && <Modal title="Quick actions" close={() => setPalette(false)}>
      <div className="palette">
        <label className="search-field"><Search size={16} /><input ref={commandSearch} autoFocus aria-label="Search actions" value={paletteQuery}
          onChange={(event) => setPaletteQuery(event.target.value)} placeholder="Find a command or profile…"
          onKeyDown={(event) => {
            if (event.key === "ArrowDown") {
              event.preventDefault();
              commandList.current?.querySelector("button")?.focus();
            }
            if (event.key === "Enter") commands[0]?.run();
          }} /></label>
        <div className="commands" ref={commandList}>{commands.length ? commands.map(({ label, icon: Icon, run }, index) => <button
          key={`${label}-${index}`} onClick={run} onKeyDown={(event) => {
            if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
            event.preventDefault();
            const next = event.key === "ArrowDown" ? event.currentTarget.nextElementSibling :
              event.currentTarget.previousElementSibling ?? commandSearch.current;
            if (next instanceof HTMLElement) next.focus();
          }}><Icon size={16} /><span>{label}</span><ChevronRight size={14} /></button>) :
          <p className="muted">No actions found.</p>}</div>
      </div>
    </Modal>}
  </div>;
}

createRoot(document.getElementById("root")!).render(<App />);
