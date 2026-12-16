import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { CopyReport } from "./Fault";
import { open } from "@tauri-apps/plugin-dialog";

// The limits as they are saved: every limit may be absent.
type Bedtime = { at: string; until: string; lead_minutes: number };
type Kind = { daily_cap_minutes?: number | null; bedtime?: Bedtime | null };
type Days = { kind: string } | { weekdays: number[] };
type Commitment = { id: string; name: string; days: Days; from: string; to: string; allowance_minutes: number };
type Limits = {
  made_on?: string;
  day_turns_at?: string | null;
  week: string[];
  kinds: Record<string, Kind>;
  /** A night with a bedtime of its own, by the weekday it begins on; null: none. */
  nights?: Record<string, Bedtime | null>;
  weekly_cap_minutes?: number | null;
  commitments: Commitment[];
};
type Settings = { volume?: number; sounds?: Record<string, string> };

const KINDS = ["work day", "free day"];
const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
// each bell: its name in the settings, when it rings, what rings unless changed
const BELLS: [string, string, string][] = [
  ["cap_ahead", "Ahead of a cap", "one stroke of the ship's bell"],
  ["cap_reached", "A cap reached, and past it", "a pair on the ship's bell"],
  ["commitment", "A commitment", "the heavy toll"],
  ["bedtime_ahead", "Ahead of bedtime", "one stroke of the deep bell"],
  ["bedtime", "Bedtime", "eight bells"],
];

/** A line icon, the size of the text beside it. */
function Icon({ d, fill }: { d: string; fill?: boolean }) {
  return (
    <svg viewBox="0 0 24 24" width="16" height="16" fill={fill ? "currentColor" : "none"} stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={d} />
    </svg>
  );
}
const NOTHING_SET: Limits = {
  week: ["work day", "work day", "work day", "work day", "work day", "free day", "free day"],
  kinds: {},
  commitments: [],
};

const minutes = (time: string) => Number(time.slice(0, 2)) * 60 + Number(time.slice(3, 5));
const clock = (m: number) => `${String(Math.floor(m / 60) % 24).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;

/** The hour the day turns over: set, else where the earliest bedtime ends, else six. */
function turnOf(limits: Limits): string {
  if (limits.day_turns_at) return limits.day_turns_at;
  const ends = [...Object.values(limits.kinds).map((k) => k.bedtime), ...Object.values(limits.nights ?? {})].flatMap((b) => (b ? [b.until] : []));
  return ends.length ? ends.sort()[0] : "06:00";
}

/** The bedtime the rule gives a night: the one set for the kind of day that follows. */
const ruled = (limits: Limits, weekday: number) => limits.kinds[limits.week[(weekday + 1) % 7]]?.bedtime ?? null;

/** The bedtime of the night that begins on a weekday: its own if it has one, else the rule's. */
function bedtimeOf(limits: Limits, weekday: number): Bedtime | null {
  const own = limits.nights?.[weekday];
  return own !== undefined ? own : ruled(limits, weekday);
}

/** A saved set with what it leaves out written as what that means. */
function filled(l: Limits): Limits {
  const kinds = Object.fromEntries(
    Object.entries(l.kinds ?? {}).map(([name, k]) => [name, { ...k, bedtime: k.bedtime ? { ...k.bedtime, lead_minutes: k.bedtime.lead_minutes ?? 30 } : k.bedtime }]),
  );
  const commitments = (l.commitments ?? []).map((c) => ({ ...c, allowance_minutes: c.allowance_minutes ?? 0 }));
  const nights = Object.fromEntries(Object.entries(l.nights ?? {}).map(([n, b]) => [n, b ? { ...b, lead_minutes: b.lead_minutes ?? 30 } : null]));
  return { ...NOTHING_SET, ...l, kinds, commitments, nights };
}

/** A length of time as hours and minutes. */
function Span({ value, onChange }: { value: number; onChange: (minutes: number) => void }) {
  return (
    <>
      <input type="number" min={0} max={168} value={Math.floor(value / 60)} onChange={(e) => onChange(Math.max(0, Number(e.target.value)) * 60 + (value % 60))} />
      <span className="dim">h</span>
      <input type="number" min={0} max={59} step={5} value={value % 60} onChange={(e) => onChange(Math.floor(value / 60) * 60 + Math.min(59, Math.max(0, Number(e.target.value))))} />
      <span className="dim">min</span>
    </>
  );
}

type Band = { key: string; top: number; height: number; label: string; title: string; bedtime: boolean };

/** The week drawn: each day from its turn-over hour, the slots where they fall. */
function Week({ limits, onKind }: { limits: Limits; onKind: (weekday: number, kind: string) => void }) {
  const turn = minutes(turnOf(limits));
  const marks = [0, 3, 6, 9, 12, 15, 18, 21];
  // a slot that runs past the day's turn goes on at the top of the next day
  const days: Band[][] = WEEKDAYS.map(() => []);
  const draw = (weekday: number, key: string, from: string, to: string, label: string, bedtime: boolean) => {
    const start = (minutes(from) - turn + 1440) % 1440;
    const length = (minutes(to) - minutes(from) + 1440) % 1440 || 1440;
    const today = Math.min(length, 1440 - start);
    const title = `${label} ${from}–${to}`;
    days[weekday].push({ key, top: start, height: today, label, title, bedtime });
    if (length > today) days[(weekday + 1) % 7].push({ key: `${key}+`, top: 0, height: length - today, label, title, bedtime });
  };
  WEEKDAYS.forEach((_, weekday) => {
    const kind = limits.week[weekday];
    const bedtime = bedtimeOf(limits, weekday);
    if (bedtime) draw(weekday, "bedtime", bedtime.at, bedtime.until, `Bedtime ${bedtime.at}`, true);
    limits.commitments
      .filter((c) => ("kind" in c.days ? c.days.kind === kind : c.days.weekdays.includes(weekday)))
      .forEach((c) => draw(weekday, c.id, c.from, c.to, c.name, false));
  });
  return (
    <div className="week">
      <div />
      {WEEKDAYS.map((name, weekday) => (
        <div className="head" key={name}>
          <div>{name}</div>
          <select value={limits.week[weekday]} onChange={(e) => onKind(weekday, e.target.value)}>
            {KINDS.map((k) => (
              <option key={k}>{k}</option>
            ))}
          </select>
        </div>
      ))}
      <div className="hours">
        {marks.map((h) => (
          <span key={h} style={{ top: `${(h / 24) * 100}%` }}>
            {clock(turn + h * 60)}
          </span>
        ))}
      </div>
      {WEEKDAYS.map((name, weekday) => {
        const cap = limits.kinds[limits.week[weekday]]?.daily_cap_minutes;
        return (
          <div className="day" key={name} title={cap ? `cap ${Math.floor(cap / 60)} h ${cap % 60} min` : "no cap"}>
            {marks.slice(1).map((h) => (
              <div className="tick" key={h} style={{ top: `${(h / 24) * 100}%` }} />
            ))}
            {days[weekday].map((b) => (
              <div className={b.bedtime ? "band bedtime" : "band commitment"} key={b.key} title={b.title} style={{ top: `${(b.top / 1440) * 100}%`, height: `${(b.height / 1440) * 100}%` }}>
                {b.label}
              </div>
            ))}
          </div>
        );
      })}
    </div>
  );
}

export default function Setup({ files }: { files: string[] }) {
  const [limits, setLimits] = useState<Limits | null>(null);
  const [settings, setSettings] = useState<Settings>({});
  const [said, setSaid] = useState<{ error?: string; saved?: string }>({});
  const [changed, setChanged] = useState(false);
  const [ringing, setRinging] = useState<string | null>(null);
  // whether Windows starts the app at sign-in; null: not known yet
  const [atSignIn, setAtSignIn] = useState<boolean | null>(null);
  const [version, setVersion] = useState("");

  useEffect(() => {
    invoke<Limits | null>("limits_now")
      .then((l) => setLimits(l ? filled(l) : NOTHING_SET))
      .catch((e) => {
        setLimits(NOTHING_SET);
        setSaid({ error: String(e) });
      });
    invoke<Settings>("settings_now").then(setSettings).catch((e) => setSaid({ error: String(e) }));
    invoke<boolean>("starts_with_windows").then(setAtSignIn).catch(() => setAtSignIn(null));
    invoke<string>("version").then(setVersion).catch(() => {});
  }, []);

  async function startAtSignIn(on: boolean) {
    try {
      await invoke("start_with_windows", { on });
      setAtSignIn(await invoke<boolean>("starts_with_windows"));
    } catch (e) {
      setSaid({ error: String(e) });
    }
  }

  if (!limits) return null;

  const change = (next: Limits) => {
    setLimits(next);
    setChanged(true);
    setSaid({});
  };
  const changeKind = (name: string, kind: Kind) => change({ ...limits, kinds: { ...limits.kinds, [name]: kind } });
  const changeCommitment = (id: string, patch: Partial<Commitment>) =>
    change({ ...limits, commitments: limits.commitments.map((c) => (c.id === id ? { ...c, ...patch } : c)) });

  const save = async () => {
    // a kind with nothing set is left out, as is every limit not set
    const kinds = Object.fromEntries(Object.entries(limits.kinds).filter(([, k]) => k.daily_cap_minutes != null || k.bedtime));
    const unnamed = limits.commitments.find((c) => !c.name.trim());
    if (unnamed) return setSaid({ error: "A commitment needs a name." });
    try {
      // what is not set is absent from the file, not null in it
      const set = JSON.parse(JSON.stringify({ ...limits, kinds, nights: undefined, made_on: undefined }, (_key, value) => (value === null ? undefined : value)));
      // but a night set to have no bedtime says so with a null
      if (Object.keys(limits.nights ?? {}).length) set.nights = limits.nights;
      const day = await invoke<string>("save_limits", { set });
      setChanged(false);
      setSaid({ saved: `Saved. These limits judge from ${day} on; the days before keep the verdict they had.` });
    } catch (e) {
      setSaid({ error: String(e) });
    }
  };

  const changeSettings = async (next: Settings) => {
    setSettings(next);
    try {
      await invoke("save_settings", { settings: next });
    } catch (e) {
      setSaid({ error: String(e) });
    }
  };
  const volume = settings.volume ?? 0.4;
  const sounds = settings.sounds ?? {};
  const pick = async (bell: string) => {
    const file = await open({ multiple: false, filters: [{ name: "Sound", extensions: ["mp3", "wav", "ogg", "flac"] }] });
    if (typeof file === "string") changeSettings({ ...settings, sounds: { ...sounds, [bell]: file } });
  };
  const forget = (bell: string) => {
    const rest = { ...sounds };
    delete rest[bell];
    changeSettings({ ...settings, sounds: rest });
  };

  const ring = async (key: string, bell: string) => {
    setRinging(key);
    try {
      await invoke("try_bell", { name: bell, volume, own: sounds[key] ?? sounds[bell] ?? null });
    } catch (e) {
      setSaid({ error: String(e) });
    } finally {
      setRinging(null);
    }
  };
  /** Play, pick and forget for one sound: `key` is its name in the settings, `bell` what rings without one. */
  const soundControls = (key: string, bell: string, without: string) => (
    <>
      <button className="icon" title={ringing === key ? "Ringing" : "Play"} disabled={ringing !== null} onClick={() => ring(key, bell)}>
        {ringing === key ? <Icon d="M4 9v6M9 5v14M14 8v8M19 10v4" /> : <Icon d="M7 4.5v15l12-7.5z" fill />}
      </button>
      <button className="icon" title="Use a sound file of your own" onClick={() => pick(key)}>
        <Icon d="M3 7.5V18a1.5 1.5 0 0 0 1.5 1.5h15A1.5 1.5 0 0 0 21 18V9.5A1.5 1.5 0 0 0 19.5 8H12l-2-2.5H4.5A1.5 1.5 0 0 0 3 7.5z" />
      </button>
      {sounds[key] ? (
        <>
          <span title={sounds[key]}>{sounds[key].split(/[\\/]/).pop()}</span>
          <button className="icon bare" title={`Back to ${without}`} onClick={() => forget(key)}>
            <Icon d="M6 6l12 12M18 6L6 18" />
          </button>
        </>
      ) : (
        <span className="dim">{without}</span>
      )}
    </>
  );

  return (
    <>
      <h2>The week</h2>
      <Week limits={limits} onKind={(weekday, kind) => change({ ...limits, week: limits.week.map((k, i) => (i === weekday ? kind : k)) })} />

      <h2>Each kind of day</h2>
      <div className="cols">
        {KINDS.map((name) => {
          const kind = limits.kinds[name] ?? {};
          return (
            <div className="panel" key={name}>
              <b>{name[0].toUpperCase() + name.slice(1)}</b>
              <div className="row">
                <label>
                  <input type="checkbox" checked={kind.daily_cap_minutes != null} onChange={(e) => changeKind(name, { ...kind, daily_cap_minutes: e.target.checked ? 120 : null })} /> Cap
                </label>
                {kind.daily_cap_minutes != null && <Span value={kind.daily_cap_minutes} onChange={(m) => changeKind(name, { ...kind, daily_cap_minutes: m })} />}
              </div>
              <div className="row">
                <label>
                  <input type="checkbox" checked={!!kind.bedtime} onChange={(e) => changeKind(name, { ...kind, bedtime: e.target.checked ? { at: "23:30", until: "07:00", lead_minutes: 30 } : null })} /> Bedtime the night before
                </label>
                {kind.bedtime && (
                  <>
                    <input type="time" value={kind.bedtime.at} onChange={(e) => e.target.value && changeKind(name, { ...kind, bedtime: { ...kind.bedtime!, at: e.target.value } })} />
                  </>
                )}
              </div>
              {kind.bedtime && (
                <div className="row" style={{ gap: "0.5rem 1.5rem" }}>
                  <span className="set">
                    <span className="dim">until</span>
                    <input type="time" value={kind.bedtime.until} onChange={(e) => e.target.value && changeKind(name, { ...kind, bedtime: { ...kind.bedtime!, until: e.target.value } })} />
                  </span>
                  <span className="set">
                  <span className="dim">told</span>
                  <input type="number" min={0} max={240} step={5} value={kind.bedtime.lead_minutes} onChange={(e) => changeKind(name, { ...kind, bedtime: { ...kind.bedtime!, lead_minutes: Math.max(0, Number(e.target.value)) } })} />
                  <span className="dim">min ahead</span>
                  </span>
                </div>
              )}
            </div>
          );
        })}
        <div className="panel">
          <b>The whole week</b>
          <div className="row">
            <label>
              <input type="checkbox" checked={limits.weekly_cap_minutes != null} onChange={(e) => change({ ...limits, weekly_cap_minutes: e.target.checked ? 900 : null })} /> Cap
            </label>
            {limits.weekly_cap_minutes != null && <Span value={limits.weekly_cap_minutes} onChange={(m) => change({ ...limits, weekly_cap_minutes: m })} />}
          </div>
          <div className="row">
            <label>
              <input type="checkbox" checked={!!limits.day_turns_at} onChange={(e) => change({ ...limits, day_turns_at: e.target.checked ? turnOf(limits) : null })} /> The day turns at
            </label>
            {limits.day_turns_at ? (
              <input type="time" value={limits.day_turns_at} onChange={(e) => e.target.value && change({ ...limits, day_turns_at: e.target.value })} />
            ) : (
              <span className="dim">{turnOf(limits)} — where bedtime ends, or six</span>
            )}
          </div>
        </div>
      </div>

      <details open={Object.keys(limits.nights ?? {}).length > 0} style={{ marginTop: "0.75rem" }}>
        <summary className="dim" style={{ cursor: "pointer" }}>
          Bedtime night by night — a night of the week may have its own, or none
        </summary>
        <div className="panel" style={{ marginTop: "0.5rem" }}>
          {WEEKDAYS.map((name, weekday) => {
            const nights = limits.nights ?? {};
            const own = nights[weekday];
            const rule = ruled(limits, weekday);
            const setNight = (value: Bedtime | null | undefined) => {
              const next = { ...nights };
              if (value === undefined) delete next[weekday];
              else next[weekday] = value;
              change({ ...limits, nights: next });
            };
            return (
              <div className="row" key={name}>
                <span style={{ width: "6em" }}>{name} night</span>
                <select
                  value={own === undefined ? "rule" : own === null ? "none" : "own"}
                  onChange={(e) => setNight(e.target.value === "rule" ? undefined : e.target.value === "none" ? null : (rule ?? { at: "23:30", until: "07:00", lead_minutes: 30 }))}
                >
                  <option value="rule">by the rule</option>
                  <option value="own">its own</option>
                  <option value="none">no bedtime</option>
                </select>
                {own ? (
                  <>
                    <input type="time" value={own.at} onChange={(e) => e.target.value && setNight({ ...own, at: e.target.value })} />
                    <span className="dim">until</span>
                    <input type="time" value={own.until} onChange={(e) => e.target.value && setNight({ ...own, until: e.target.value })} />
                    <span className="dim">told</span>
                    <input type="number" min={0} max={240} step={5} value={own.lead_minutes} onChange={(e) => setNight({ ...own, lead_minutes: Math.max(0, Number(e.target.value)) })} />
                    <span className="dim">min ahead</span>
                  </>
                ) : (
                  own === undefined && (
                    <span className="dim">
                      {rule ? `${rule.at} until ${rule.until}` : "none"} — before a {limits.week[(weekday + 1) % 7]}
                    </span>
                  )
                )}
              </div>
            );
          })}
        </div>
      </details>

      <h2>Commitments</h2>
      <div className="panel">
        {limits.commitments.length === 0 && <div className="dim">None. A commitment is a slot of the week kept for something else.</div>}
        {limits.commitments.map((c) => (
          <div className="commitment" key={c.id}>
            <div className="row">
            <input placeholder="What it is kept for" value={c.name} onChange={(e) => changeCommitment(c.id, { name: e.target.value })} style={{ width: "13em" }} />
            <select
              value={"kind" in c.days ? c.days.kind : "chosen"}
              onChange={(e) => changeCommitment(c.id, { days: e.target.value === "chosen" ? { weekdays: [0, 1, 2, 3, 4] } : { kind: e.target.value } })}
            >
              {KINDS.map((k) => (
                <option key={k} value={k}>
                  every {k}
                </option>
              ))}
              <option value="chosen">chosen days</option>
            </select>
            {"weekdays" in c.days &&
              WEEKDAYS.map((name, weekday) => {
                const days = (c.days as { weekdays: number[] }).weekdays;
                const on = days.includes(weekday);
                return (
                  <button key={name} className={on ? "chip on" : "chip"} onClick={() => changeCommitment(c.id, { days: { weekdays: on ? days.filter((d) => d !== weekday) : [...days, weekday].sort() } })}>
                    {name}
                  </button>
                );
              })}
            <button
              className="plain"
              style={{ marginLeft: "auto" }}
              onClick={() => {
                change({ ...limits, commitments: limits.commitments.filter((o) => o.id !== c.id) });
                if (sounds[`commitment:${c.id}`]) forget(`commitment:${c.id}`);
              }}
            >
              Remove
            </button>
            </div>
            <div className="row">
            <span className="set">
            <span className="dim">from</span>
            <input type="time" value={c.from} onChange={(e) => e.target.value && changeCommitment(c.id, { from: e.target.value })} />
            <span className="dim">to</span>
            <input type="time" value={c.to} onChange={(e) => e.target.value && changeCommitment(c.id, { to: e.target.value })} />
            </span>
            <span className="set">
            <span className="dim">play allowed</span>
            <Span value={c.allowance_minutes} onChange={(m) => changeCommitment(c.id, { allowance_minutes: m })} />
            </span>
            <span className="set">
            <span className="dim">bell</span>
            {soundControls(`commitment:${c.id}`, "commitment", "as every commitment")}
            </span>
            {minutes(c.from) < minutes(turnOf(limits)) && (
              <span className="dim" title="A day runs from the hour it turns to the next; a time before that hour is the end of the day's night.">
                before the day turns at {turnOf(limits)}: the morning after
              </span>
            )}
            </div>
          </div>
        ))}
        <div className="row">
          <button
            className="plain"
            onClick={() => change({ ...limits, commitments: [...limits.commitments, { id: `c${Date.now().toString(36)}`, name: "", days: { kind: "work day" }, from: "18:00", to: "22:00", allowance_minutes: 0 }] })}
          >
            Add a commitment
          </button>
        </div>
      </div>

      <div className="row" style={{ marginTop: "1rem" }}>
        <button className="main" disabled={!changed} onClick={save}>
          Save the limits
        </button>
        {said.error && <span className="error">{said.error}</span>}
        {said.saved && <span className="saved">{said.saved}</span>}
        {changed && !said.error && <span className="dim">Not saved yet.</span>}
      </div>

      <h2>Bells</h2>
      <div className="panel">
        <div className="row">
          <span>Volume</span>
          <input type="range" min={0} max={1} step={0.05} value={volume} onChange={(e) => changeSettings({ ...settings, volume: Number(e.target.value) })} />
          <span className="dim">{Math.round(volume * 100)}%</span>
        </div>
        {BELLS.map(([bell, label, without]) => (
          <div className="row" key={bell}>
            <span style={{ width: "13em" }}>{label}</span>
            {soundControls(bell, bell, without)}
          </div>
        ))}
        <div className="dim" style={{ marginTop: "0.4rem" }}>
          Changes to the bells are kept as you make them.
        </div>
      </div>
      <h2>The app</h2>
      <div className="panel">
        <label>
          <input type="checkbox" checked={atSignIn === true} disabled={atSignIn === null} onChange={(e) => startAtSignIn(e.target.checked)} /> Start with Windows, in the tray
        </label>
        <div className="dim" style={{ marginTop: "0.4rem" }}>
          A watch that is not kept rings no bells: without this, start Eight Bells yourself before you play.
        </div>
        <div className="row" style={{ marginTop: "0.9rem" }}>
          <span>This is version {version || "…"}.</span>
          <button className="plain" onClick={() => invoke("open_releases")}>
            See the latest version
          </button>
        </div>
        <div className="dim" style={{ marginTop: "0.4rem" }}>
          It opens the releases page in your browser. The app does not look for updates itself: it makes no connection to anything.
        </div>
      </div>
      <div className="dim" style={{ marginTop: "1rem", fontSize: 12 }}>
        Kept in plain files, yours to read and copy — your limits, your settings, and the playtime read from the game's logs:
        {files.map((file) => (
          <div key={file}>{file}</div>
        ))}
        <div style={{ marginTop: "0.6rem" }}>
          <button className="plain" onClick={() => invoke("open_folder")}>
            Open the folder
          </button>{" "}
          <CopyReport />
        </div>
        <div style={{ marginTop: "0.4rem" }}>
          When something goes wrong: the report is the app's version and the end of its log, eight-bells.log in that folder. It holds what ran and when, and the folders the game is in; read it before you paste it. Nothing is ever sent by the app.
        </div>
      </div>
    </>
  );
}
