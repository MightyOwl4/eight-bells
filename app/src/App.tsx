import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import Setup from "./Setup";
import WeekView, { type Day, mondayOf } from "./WeekView";
import "./app.css";

// The engine's answer, as far as this first screen reads it.
type Report = {
  output: {
    days: Day[];
    left: {
      today_seconds: number | null;
      week_seconds: number | null;
      commitment: { name: string; seconds: number } | null;
      next_commitment: { name: string; from: string } | null;
    };
    bells: { next: string | null };
  };
  running: "nothing" | "launcher" | "game";
  installs: string[];
  limits_file: string;
  limits_error: string | null;
  settings_file: string;
  settings_error: string | null;
  silenced_until: string | null;
};

// a bar says how much was played against the cap; when it was played is the marks' to say
const COLOUR = { within: "#4a90b8", past: "#d9a400", far: "#d2503f" };
/** Past this many times the cap, a bar turns from yellow to red. */
const SEVERE = 1.5;
/** The height of the chart's scale, without the room above it for the marks. */
const SCALE = 220;
const MARK = { kept: "#5fae6b", broken: "#d2503f", pending: "#7f8c99" };

function span(seconds: number): string {
  const minutes = Math.round(Math.abs(seconds) / 60);
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h === 0 ? `${m} min` : m === 0 ? `${h} h` : `${h} h ${m} min`;
}

export default function App() {
  const [report, setReport] = useState<Report | null>(null);
  const [tab, setTab] = useState<"playtime" | "setup">("playtime");
  // the Monday of the week looked into, if one is
  const [week, setWeek] = useState<string | null>(null);

  useEffect(() => {
    invoke<Report | null>("report").then((r) => r && setReport(r));
    const stop = listen<Report>("report", (e) => setReport(e.payload));
    return () => {
      stop.then((off) => off());
    };
  }, []);

  if (!report) {
    return <main className="page">Reading the game's logs…</main>;
  }
  const { output, running, installs } = report;
  const days = output.days.slice(-28);
  // the scale: whole hours, a line for each (every other one where there are many)
  const top = Math.max(2, Math.ceil(Math.max(...days.map((d) => Math.max(d.played_seconds, (d.cap_minutes ?? 0) * 60))) / 3600));
  const step = top > 12 ? 2 : 1;
  const hours = Array.from({ length: Math.floor(top / step) + 1 }, (_, i) => i * step);
  const perHour = SCALE / top;
  const left = output.left;

  return (
    <main className="page">
      <div className="row">
        <h1>Eight Bells</h1>
        <div className="tabs">
          <button className={tab === "playtime" ? "on" : ""} onClick={() => setTab("playtime")}>
            Playtime
          </button>
          <button className={tab === "setup" ? "on" : ""} onClick={() => setTab("setup")}>
            Setup
          </button>
        </div>
      </div>
      {tab === "setup" ? <Setup /> : <>
      <p className="dim">
        {running === "game" ? "The game is running." : running === "launcher" ? "The launcher is open." : "The game is not running."}{" "}
        {left.today_seconds === null
          ? "No cap today."
          : left.today_seconds >= 0
            ? `${span(left.today_seconds)} left today.`
            : `${span(left.today_seconds)} past today's cap.`}{" "}
        {left.week_seconds !== null &&
          (left.week_seconds >= 0 ? `${span(left.week_seconds)} left this week.` : `${span(left.week_seconds)} past this week's cap.`)}{" "}
        {left.commitment && `${left.commitment.name} is on now.`}
      </p>

      <div className="chart">
        <div className="axis">
          {hours.map((h) => (
            <span key={h} style={{ bottom: h * perHour }}>
              {h % step === 0 ? `${h} h` : ""}
            </span>
          ))}
        </div>
        <div className="plot">
          {hours.map((h) => (
            <div key={h} className={h % (step * 2) === 0 ? "grid strong" : "grid"} style={{ bottom: h * perHour }} />
          ))}
          {days.map((d) => {
            const cap = d.cap_minutes === null ? null : d.cap_minutes * 60;
            const within = cap === null ? d.played_seconds : Math.min(d.played_seconds, cap);
            const past = cap === null ? 0 : Math.min(Math.max(d.played_seconds - cap, 0), cap * (SEVERE - 1));
            const far = cap === null ? 0 : Math.max(d.played_seconds - cap * SEVERE, 0);
            const px = (seconds: number) => (seconds / 3600) * perHour;
            return (
              <div key={d.day} className={d.limits_changed ? "bar changed" : "bar"} onClick={() => setWeek(mondayOf(d.day))} title={`${d.day} · ${span(d.played_seconds)}${cap ? ` of ${span(cap)}` : ""}`}>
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
        <div />
        <div className="dates">
          {days.map((d) => (
            <small key={d.day} className="dim">
              {d.day.slice(8)}
            </small>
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

      {week ? <WeekView days={output.days} monday={week} onWeek={setWeek} onClose={() => setWeek(null)} /> : <div className="dim" style={{ marginTop: 12, fontSize: 12 }}>Click a day to look into its week.</div>}

      <footer className="dim" style={{ marginTop: 32, fontSize: 13 }}>
        <div>Logs read: {installs.length ? installs.join(" · ") : "the game was not found on this machine"}</div>
        <div>
          Limits: {report.limits_file}
          {report.limits_error && <b className="error"> — not used: {report.limits_error}</b>}
        </div>
        <div>
          Settings: {report.settings_file}
          {report.settings_error && <b className="error"> — not used: {report.settings_error}</b>}
        </div>
        {report.silenced_until && <div>Silenced until {new Date(report.silenced_until).toLocaleTimeString()}</div>}
        {output.bells.next && <div>Next bell, should nothing change: {output.bells.next.replace("T", " ").slice(0, 16)}</div>}
      </footer>
      </>}
    </main>
  );
}

