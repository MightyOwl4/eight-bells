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

const COLOUR = { ok: "#4a90b8", stretched: "#d9a400", broken: "#d2503f" };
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
  const most = Math.max(3600, ...days.map((d) => Math.max(d.played_seconds, (d.cap_minutes ?? 0) * 60)));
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

      <div style={{ display: "flex", alignItems: "flex-end", gap: 4, height: 260, marginTop: 24 }}>
        {days.map((d) => (
          <div key={d.day} className="bar" onClick={() => setWeek(mondayOf(d.day))} title={`${d.day} · ${span(d.played_seconds)}${d.cap_minutes ? ` of ${span(d.cap_minutes * 60)}` : ""}`} style={{ flex: 1, display: "flex", flexDirection: "column", alignItems: "center", height: "100%", justifyContent: "flex-end", borderLeft: d.limits_changed ? "2px dashed #9fb0c0" : undefined }}>
            <div style={{ display: "flex", flexDirection: "column", gap: 2, marginBottom: 4 }}>
              {d.commitments.map((c) => (
                <span key={c.id} title={`${c.name}: ${c.state}`} style={{ width: 8, height: 8, borderRadius: 4, background: MARK[c.state] }} />
              ))}
            </div>
            <div style={{ width: "100%", height: `${(d.played_seconds / most) * 200}px`, background: COLOUR[d.colour], borderRadius: "3px 3px 0 0", position: "relative" }}>
              {d.cap_minutes !== null && (
                <div style={{ position: "absolute", left: -2, right: -2, bottom: `${((d.cap_minutes * 60) / most) * 200}px`, borderTop: "2px solid #e8edf2" }} />
              )}
            </div>
            <small className="dim" style={{ marginTop: 4 }}>{d.day.slice(8)}</small>
          </div>
        ))}
      </div>

      {week ? <WeekView days={output.days} monday={week} onWeek={setWeek} onClose={() => setWeek(null)} /> : <div className="dim" style={{ marginTop: 12, fontSize: 12 }}>Click a day to look into its week.</div>}

      <footer className="dim" style={{ marginTop: 32, fontSize: 13 }}>
        <div>Logs read: {installs.length ? installs.join(" · ") : "the game was not found on this machine"}</div>
        <div>
          Limits: {report.limits_file}
          {report.limits_error && <b style={{ color: COLOUR.broken }}> — not used: {report.limits_error}</b>}
        </div>
        <div>
          Settings: {report.settings_file}
          {report.settings_error && <b style={{ color: COLOUR.broken }}> — not used: {report.settings_error}</b>}
        </div>
        {report.silenced_until && <div>Silenced until {new Date(report.silenced_until).toLocaleTimeString()}</div>}
        {output.bells.next && <div>Next bell, should nothing change: {output.bells.next.replace("T", " ").slice(0, 16)}</div>}
      </footer>
      </>}
    </main>
  );
}

