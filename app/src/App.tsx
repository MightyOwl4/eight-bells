import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import logo from "../icon.svg";
import Fault from "./Fault";
import Setup from "./Setup";
import Statistics from "./Statistics";
import WeekView, { type Day, mondayOf, shifted } from "./WeekView";
import "./app.css";

type Week = { week: string; played_seconds: number; cap_minutes: number | null };
// What is so now: asked of the app every couple of seconds.
type Report = {
  output: {
    days: Day[];
    weeks: Week[];
    left: {
      today_seconds: number | null;
      week_seconds: number | null;
      commitment: { name: string; seconds: number; until: string } | null;
      next_commitment: { name: string; from: string } | null;
    };
    bells: { next: string | null };
  };
  /** The player's day now. */
  today: string;
  running: "nothing" | "launcher" | "game" | "universe";
  installs: string[];
  limits_file: string;
  limits_error: string | null;
  settings_file: string;
  settings_error: string | null;
  silenced_until: string | null;
};
// Every day there is a log for, judged: it comes when it has changed.
type History = { days: Day[] };

// a bar says how much was played against the cap; when it was played is the marks' to say
const COLOUR = { within: "#4a90b8", past: "#d9a400", far: "#d2503f" };
/** Past this many times the cap, a bar turns from yellow to red. */
const SEVERE = 1.5;
/** The height of the chart's scale, without the room above it for the marks. */
const SCALE = 200;
const MARK = { kept: "#5fae6b", broken: "#d2503f", pending: "#7f8c99" };
const RUNNING = {
  universe: "In the 'verse",
  game: "The game is running, outside the 'verse",
  launcher: "The launcher is open",
  nothing: "The game is not running",
};

function span(seconds: number): string {
  const minutes = Math.round(Math.abs(seconds) / 60);
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h === 0 ? `${m} min` : m === 0 ? `${h} h` : `${h} h ${m} min`;
}
const time = (moment: string) => new Date(moment).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" });
const shortDate = (day: string) => new Date(`${day}T12:00:00`).toLocaleDateString(undefined, { day: "numeric", month: "short" });

/** A length of time, short: 3h 11m. */
function short(seconds: number): string {
  const minutes = Math.round(Math.abs(seconds) / 60);
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h === 0 ? `${m}m` : m === 0 ? `${h}h` : `${h}h ${m}m`;
}

/** An allowance as a slim bar: full at the start of the day or week, drawn down as play goes on. */
function Meter({ label, cap, left }: { label: string; cap: number; left: number }) {
  const over = -left;
  // once it is spent the bar is empty, and its edge and words say how far past
  const tone = over > cap * (SEVERE - 1) ? COLOUR.far : over > 0 ? COLOUR.past : undefined;
  return (
    <div className="meter" style={tone ? { borderColor: tone } : undefined} title={`${span(cap - left)} played of ${span(cap)}`}>
      <div className="fill" style={{ width: `${Math.max(0, Math.min(1, left / cap)) * 100}%` }} />
      <span className="what">
        {label}
        <b>{short(cap)}</b>
      </span>
      <span className="of" style={tone ? { color: tone } : undefined}>
        {left >= 0 ? `${short(left)} left` : `${short(over)} over`}
      </span>
    </div>
  );
}

export default function App() {
  const [report, setReport] = useState<Report | null>(null);
  const [history, setHistory] = useState<History | null>(null);
  const [tab, setTab] = useState<"playtime" | "statistics" | "setup">("playtime");
  // how many four-week pages back the chart is turned
  const [back, setBack] = useState(0);
  // the Monday of the week looked into; none chosen: the last on the page
  const [chosen, setChosen] = useState<string | null>(null);

  useEffect(() => {
    invoke<Report | null>("report").then((r) => r && setReport(r));
    invoke<History | null>("history").then((h) => h && setHistory(h));
    const stops = [listen<Report>("report", (e) => setReport(e.payload)), listen<History>("history", (e) => setHistory(e.payload))];
    return () => stops.forEach((stop) => stop.then((off) => off()));
  }, []);

  const thisWeek = report ? mondayOf(report.today) : "";
  const todayCap = report?.output.days.find((d) => d.day === report.today)?.cap_minutes ?? null;
  const weekCap = report?.output.weeks.find((w) => w.week === thisWeek)?.cap_minutes ?? null;
  const header = (
    <header>
      <div className="brand">
        <div className="name">
          <img src={logo} alt="" width={30} height={30} />
          <h1>Eight Bells</h1>
        </div>
        <div className="slogan">
          Eight bells: you are relieved.
          <br />
          Go below, or bed-log.
        </div>
      </div>
      <div className="meters">
        {report && todayCap !== null && report.output.left.today_seconds !== null && <Meter label="Today" cap={todayCap * 60} left={report.output.left.today_seconds} />}
        {report && weekCap !== null && report.output.left.week_seconds !== null && <Meter label="This week" cap={weekCap * 60} left={report.output.left.week_seconds} />}
      </div>
      <div className="tabs">
        <button className={tab === "playtime" ? "on" : ""} onClick={() => setTab("playtime")}>
          Playtime
        </button>
        <button className={tab === "statistics" ? "on" : ""} onClick={() => setTab("statistics")}>
          Statistics
        </button>
        <button className={tab === "setup" ? "on" : ""} onClick={() => setTab("setup")}>
          Setup
        </button>
      </div>
    </header>
  );
  if (!report || !history) {
    return (
      <div className="app">
        {header}
        <main className="page dim">Reading the game's logs…</main>
      </div>
    );
  }

  const { output, today, running } = report;
  const left = output.left;

  // the page: four whole weeks, the last of them this week when not turned back
  const first = shifted(thisWeek, -21 - back * 28);
  const mondays = [0, 7, 14, 21].map((d) => shifted(first, d));
  const week = chosen && mondays.includes(chosen) ? chosen : mondays[3];
  const byDay = new Map(history.days.map((d) => [d.day, d]));
  const earlier = history.days.length > 0 && history.days[0].day < first;
  const turn = (pages: number) => {
    setBack(back + pages);
    setChosen(null);
  };
  // the scale: whole hours, a line for each (every other one where there are many)
  const shown = mondays.flatMap((m) => [0, 1, 2, 3, 4, 5, 6].map((d) => byDay.get(shifted(m, d)))).flatMap((d) => (d ? [d] : []));
  const top = Math.max(2, Math.ceil(Math.max(0, ...shown.map((d) => Math.max(d.played_seconds, (d.cap_minutes ?? 0) * 60))) / 3600));
  const step = top > 12 ? 2 : 1;
  const hours = Array.from({ length: Math.floor(top / step) + 1 }, (_, i) => i * step);
  const perHour = SCALE / top;
  const px = (seconds: number) => (seconds / 3600) * perHour;

  return (
    <div className="app">
      {header}
      <main className="page">
        {tab === "setup" ? (
          <Setup files={[report.limits_file, report.settings_file, report.limits_file.replace(/limits\.json$/, "runs.json")]} />
        ) : tab === "statistics" ? (
          <Fault>
            <Statistics today={today} />
          </Fault>
        ) : (
          <>
            <div className="row" style={{ marginTop: "0.5rem" }}>
              <button className="plain" disabled={!earlier} onClick={() => turn(1)}>
                Earlier
              </button>
              <button className="plain" disabled={back === 0} onClick={() => turn(-1)}>
                Later
              </button>
              <span className="dim">
                {shortDate(first)} – {shortDate(shifted(first, 27))}
              </span>
            </div>
            <div className="chart">
              <div className="axis">
                {hours.map((h) => (
                  <span key={h} style={{ bottom: h * perHour }}>
                    {h % step === 0 ? `${h} h` : ""}
                  </span>
                ))}
              </div>
              <div className="plot">
                <div className="lines">
                  {hours.map((h) => (
                    <div key={h} className={h % (step * 2) === 0 ? "grid strong" : "grid"} style={{ bottom: h * perHour }} />
                  ))}
                </div>
                {mondays.map((monday) => (
                  <div key={monday} className={monday === week ? "wk on" : "wk"} onClick={() => setChosen(monday)} title={`The week of ${shortDate(monday)}`}>
                    <div className="bars">
                      {[0, 1, 2, 3, 4, 5, 6].map((offset) => {
                        const day = shifted(monday, offset);
                        const d = byDay.get(day);
                        if (!d) return <div key={day} className="bar" />;
                        const cap = d.cap_minutes === null ? null : d.cap_minutes * 60;
                        const within = cap === null ? d.played_seconds : Math.min(d.played_seconds, cap);
                        const past = cap === null ? 0 : Math.min(Math.max(d.played_seconds - cap, 0), cap * (SEVERE - 1));
                        const far = cap === null ? 0 : Math.max(d.played_seconds - cap * SEVERE, 0);
                        return (
                          <div key={day} className={d.limits_changed ? "bar changed" : "bar"} title={`${shortDate(day)} · ${span(d.played_seconds)}${cap ? ` of ${span(cap)}` : ""}`}>
                            <div className="marks">
                              {d.commitments.map((c) => (
                                <span key={c.id} title={`${c.name}: ${c.state}`} style={{ background: MARK[c.state] }} />
                              ))}
                            </div>
                            {far > 0 && <div className="part" style={{ height: px(far), background: COLOUR.far }} />}
                            {past > 0 && <div className="part" style={{ height: px(past), background: COLOUR.past }} />}
                            {within > 0 && <div className="part" style={{ height: px(within), background: COLOUR.within }} />}
                          </div>
                        );
                      })}
                    </div>
                    <div className="dates">
                      {[0, 1, 2, 3, 4, 5, 6].map((offset) => {
                        const day = shifted(monday, offset);
                        return (
                          <small key={day} className={day === today ? "today" : day > today ? "ahead" : ""}>
                            {day.slice(8)}
                          </small>
                        );
                      })}
                    </div>
                  </div>
                ))}
              </div>
            </div>
            <div className="dim legend">
              <i style={{ background: COLOUR.within }} /> within the day's cap
              <i style={{ background: COLOUR.past }} /> past it
              <i style={{ background: COLOUR.far }} /> past one and a half times the cap
              <i className="dot" style={{ background: MARK.kept }} /> a commitment kept
              <i className="dot" style={{ background: MARK.broken }} /> broken
              <i className="dot" style={{ background: MARK.pending }} /> still to come
            </div>

            <WeekView days={history.days} monday={week} today={today} />
          </>
        )}
      </main>
      <footer className="status">
        <span className={`lamp ${running}`} />
        <span>{RUNNING[running]}</span>
        {left.commitment && (
          <span>
            {left.commitment.name} until {time(left.commitment.until)} · {left.commitment.seconds > 0 ? `${span(left.commitment.seconds)} of play left in it` : "no play in it"}
          </span>
        )}
        <span className="dim paths" title={report.installs.join("\n")}>
          {report.installs.length ? report.installs.join(" · ") : "the game was not found on this machine"}
        </span>
        {report.limits_error && <b className="error">Limits not used: {report.limits_error}</b>}
        {report.settings_error && <b className="error">Settings not used: {report.settings_error}</b>}
        {report.silenced_until && <span className="dim">Silenced until {time(report.silenced_until)}</span>}
        {output.bells.next && !report.silenced_until && <span className="dim">Next bell {time(output.bells.next)}</span>}
      </footer>
    </div>
  );
}
