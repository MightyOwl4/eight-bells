import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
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
  weekly_cap_minutes?: number | null;
  commitments: Commitment[];
};
type Settings = { volume?: number; sounds?: Record<string, string> };

const KINDS = ["work day", "free day"];
const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const BELLS: [string, string][] = [
  ["cap_ahead", "Ahead of a cap"],
  ["cap_reached", "A cap reached, and past it"],
  ["commitment", "A commitment"],
  ["bedtime_ahead", "Ahead of bedtime"],
  ["bedtime", "Bedtime"],
];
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
  const ends = Object.values(limits.kinds).flatMap((k) => (k.bedtime ? [k.bedtime.until] : []));
  return ends.length ? ends.sort()[0] : "06:00";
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

/** The week drawn: each day from its turn-over hour, the slots where they fall. */
function Week({ limits, onKind }: { limits: Limits; onKind: (weekday: number, kind: string) => void }) {
  const turn = minutes(turnOf(limits));
  const place = (from: string, to: string) => {
    const start = (minutes(from) - turn + 1440) % 1440;
    const length = (minutes(to) - minutes(from) + 1440) % 1440 || 1440;
    return { top: `${(start / 1440) * 100}%`, height: `${(Math.min(length, 1440 - start) / 1440) * 100}%` };
  };
  const marks = [0, 3, 6, 9, 12, 15, 18, 21];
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
        const kind = limits.week[weekday];
        const bedtime = limits.kinds[kind]?.bedtime;
        const cap = limits.kinds[kind]?.daily_cap_minutes;
        const here = limits.commitments.filter((c) => ("kind" in c.days ? c.days.kind === kind : c.days.weekdays.includes(weekday)));
        return (
          <div className="day" key={name} title={cap ? `cap ${Math.floor(cap / 60)} h ${cap % 60} min` : "no cap"}>
            {marks.slice(1).map((h) => (
              <div className="tick" key={h} style={{ top: `${(h / 24) * 100}%` }} />
            ))}
            {bedtime && (
              <div className="band bedtime" style={place(bedtime.at, bedtime.until)}>
                Bedtime {bedtime.at}
              </div>
            )}
            {here.map((c) => (
              <div className="band commitment" key={c.id} style={place(c.from, c.to)} title={`${c.name} ${c.from}–${c.to}`}>
                {c.name}
              </div>
            ))}
          </div>
        );
      })}
    </div>
  );
}

export default function Setup() {
  const [limits, setLimits] = useState<Limits | null>(null);
  const [settings, setSettings] = useState<Settings>({});
  const [said, setSaid] = useState<{ error?: string; saved?: string }>({});
  const [changed, setChanged] = useState(false);

  useEffect(() => {
    invoke<Limits | null>("limits_now")
      .then((l) => setLimits(l ? { ...NOTHING_SET, ...l, kinds: l.kinds ?? {}, commitments: l.commitments ?? [] } : NOTHING_SET))
      .catch((e) => {
        setLimits(NOTHING_SET);
        setSaid({ error: String(e) });
      });
    invoke<Settings>("settings_now").then(setSettings).catch((e) => setSaid({ error: String(e) }));
  }, []);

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
      const set = JSON.parse(JSON.stringify({ ...limits, kinds, made_on: undefined }, (_key, value) => (value === null ? undefined : value)));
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
                  <input type="checkbox" checked={!!kind.bedtime} onChange={(e) => changeKind(name, { ...kind, bedtime: e.target.checked ? { at: "23:30", until: "07:00", lead_minutes: 30 } : null })} /> Bedtime
                </label>
                {kind.bedtime && (
                  <>
                    <input type="time" value={kind.bedtime.at} onChange={(e) => e.target.value && changeKind(name, { ...kind, bedtime: { ...kind.bedtime!, at: e.target.value } })} />
                    <span className="dim">until</span>
                    <input type="time" value={kind.bedtime.until} onChange={(e) => e.target.value && changeKind(name, { ...kind, bedtime: { ...kind.bedtime!, until: e.target.value } })} />
                    <span className="dim">told</span>
                    <input type="number" min={0} max={240} step={5} value={kind.bedtime.lead_minutes} onChange={(e) => changeKind(name, { ...kind, bedtime: { ...kind.bedtime!, lead_minutes: Math.max(0, Number(e.target.value)) } })} />
                    <span className="dim">min ahead</span>
                  </>
                )}
              </div>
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

      <h2>Commitments</h2>
      <div className="panel">
        {limits.commitments.length === 0 && <div className="dim">None. A commitment is a slot of the week kept for something else.</div>}
        {limits.commitments.map((c) => (
          <div className="row" key={c.id}>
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
            <input type="time" value={c.from} onChange={(e) => e.target.value && changeCommitment(c.id, { from: e.target.value })} />
            <span className="dim">to</span>
            <input type="time" value={c.to} onChange={(e) => e.target.value && changeCommitment(c.id, { to: e.target.value })} />
            <span className="dim">play allowed</span>
            <Span value={c.allowance_minutes} onChange={(m) => changeCommitment(c.id, { allowance_minutes: m })} />
            <button className="plain" onClick={() => change({ ...limits, commitments: limits.commitments.filter((o) => o.id !== c.id) })}>
              Remove
            </button>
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
        {BELLS.map(([bell, label]) => (
          <div className="row" key={bell}>
            <span style={{ width: "13em" }}>{label}</span>
            <button className="plain" onClick={() => invoke("try_bell", { name: bell, volume, own: sounds[bell] ?? null })}>
              Try
            </button>
            <button className="plain" onClick={() => pick(bell)}>
              A sound of your own…
            </button>
            {sounds[bell] ? (
              <>
                <span className="dim" title={sounds[bell]}>
                  {sounds[bell].split(/[\\/]/).pop()}
                </span>
                <button className="plain" onClick={() => forget(bell)}>
                  Back to the bell
                </button>
              </>
            ) : (
              <span className="dim">the ship's bell</span>
            )}
          </div>
        ))}
        <div className="dim" style={{ marginTop: "0.4rem" }}>
          Changes to the bells are kept as you make them.
        </div>
      </div>
    </>
  );
}
