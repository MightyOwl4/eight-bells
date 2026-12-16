import { useEffect, useState } from "react";
// One week as it was lived: each day from the hour it turned, the
// commitments and bedtime as bands, play where it fell — red from the
// moment it broke a commitment.

export type Stretch = { from: string; to: string };
export type Occurrence = { id: string; name: string; from: string; to: string; state: "kept" | "broken" | "pending"; broken_at: string | null };
export type Day = {
  day: string;
  from: string;
  kind: string | null;
  played_seconds: number;
  play: Stretch[];
  cap_minutes: number | null;
  colour: "ok" | "stretched" | "broken";
  commitments: Occurrence[];
  limits_changed: boolean;
};

const DAY = 86_400_000;
const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const at = (moment: string) => new Date(moment).getTime();
const dateOf = (day: string) => new Date(`${day}T12:00:00`);
const iso = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;

/** The Monday of the week a day is in. */
export function mondayOf(day: string): string {
  const d = dateOf(day);
  d.setDate(d.getDate() - ((d.getDay() + 6) % 7));
  return iso(d);
}
export function shifted(day: string, days: number): string {
  const d = dateOf(day);
  d.setDate(d.getDate() + days);
  return iso(d);
}

function span(seconds: number): string {
  const minutes = Math.round(seconds / 60);
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h === 0 ? `${m} min` : m === 0 ? `${h} h` : `${h} h ${m}`;
}

/** How a day's play stands against its cap: within, past it, or past one and a half times. */
function amount(d: Day): string {
  if (d.cap_minutes === null) return "";
  const cap = d.cap_minutes * 60;
  return d.played_seconds > cap * 1.5 ? "far" : d.played_seconds > cap ? "past" : "";
}

/** A window this high has room for the taller week under the chart. Kept in step with the same number in app.css. */
const TALL = "(min-height: 1120px)";
function useTall(): boolean {
  const [tall, setTall] = useState(() => window.matchMedia(TALL).matches);
  useEffect(() => {
    const media = window.matchMedia(TALL);
    const heed = () => setTall(media.matches);
    media.addEventListener("change", heed);
    return () => media.removeEventListener("change", heed);
  }, []);
  return tall;
}

export default function WeekView({ days, monday, today }: { days: Day[]; monday: string; today: string }) {
  const week = WEEKDAYS.map((_, i) => shifted(monday, i));
  const byDay = new Map(days.map((d) => [d.day, d]));
  // where play is red: inside a broken commitment, from the moment it broke
  const broken = days.flatMap((d) => d.commitments.filter((c) => c.broken_at).map((c) => [at(c.broken_at!), at(c.to)] as const));
  const first = week.map((d) => byDay.get(d)).find(Boolean);
  const turn = first ? new Date(first.from) : null;
  // where the window has the height for it the week is drawn half as tall again, with a line every two hours
  const tall = useTall();
  const marks = tall ? [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22] : [0, 3, 6, 9, 12, 15, 18, 21];

  return (
    <>
      <h2>The week of {dateOf(monday).toLocaleDateString(undefined, { day: "numeric", month: "long" })}</h2>
      <div className="week" style={{ marginTop: "0.75rem" }}>
        <div />
        {week.map((day, i) => (
          <div className={day === today ? "head today" : "head"} key={day}>
            {WEEKDAYS[i]} {day.slice(8)}
            <div className="dim" style={{ fontSize: 11 }}>{byDay.get(day)?.kind ?? " "}</div>
          </div>
        ))}
        <div className="hours">
          {turn &&
            marks.map((h) => (
              <span key={h} style={{ top: `${(h / 24) * 100}%` }}>
                {new Date(turn.getTime() + h * 3_600_000).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit", hour12: false })}
              </span>
            ))}
        </div>
        {week.map((day) => {
          const d = byDay.get(day);
          if (!d) return <div className="day" key={day} style={{ opacity: 0.4 }} />;
          const start = at(d.from);
          const place = (from: number, to: number) => {
            const top = Math.max(0, (from - start) / DAY);
            const bottom = Math.min(1, (to - start) / DAY);
            return { top: `${top * 100}%`, height: `${Math.max(0, bottom - top) * 100}%` };
          };
          // each stretch cut where it turns red
          const pieces = d.play.flatMap((s) => {
            const cuts = [at(s.from), at(s.to), ...broken.flat().filter((t) => t > at(s.from) && t < at(s.to))].sort((a, b) => a - b);
            return cuts.slice(0, -1).map((from, i) => ({ from, to: cuts[i + 1], red: broken.some(([a, b]) => from >= a && from < b) }));
          });
          return (
            <div className="day" key={day} style={d.limits_changed ? { borderLeft: "2px dashed var(--dim)" } : undefined}>
              {marks.slice(1).map((h) => (
                <div className="tick" key={h} style={{ top: `${(h / 24) * 100}%` }} />
              ))}
              {d.commitments.map((c) => (
                <div
                  className={`band ${c.id === "bedtime" ? "bedtime" : "commitment"} ${c.state}`}
                  key={c.id}
                  title={`${c.name} ${c.from.slice(11, 16)}–${c.to.slice(11, 16)}: ${c.state}`}
                  style={place(at(c.from), at(c.to))}
                >
                  {c.name}
                </div>
              ))}
              {pieces.map((p) => (
                <div
                  className={p.red ? "play red" : "play"}
                  key={p.from}
                  title={`${new Date(p.from).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" })}–${new Date(p.to).toLocaleTimeString(undefined, { hour: "2-digit", minute: "2-digit" })}`}
                  style={place(p.from, p.to)}
                />
              ))}
            </div>
          );
        })}
        <div />
        {week.map((day) => {
          const d = byDay.get(day);
          return (
            <div className={`foot ${day > today ? "ahead" : d ? amount(d) : ""}`} key={day}>
              {d && day <= today ? span(d.played_seconds) : ""}
              {d?.cap_minutes != null && <span className="dim">{day > today ? "cap " : " of "}{span(d.cap_minutes * 60)}</span>}
            </div>
          );
        })}
      </div>
    </>
  );
}
