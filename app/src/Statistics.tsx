import { type ReactNode, useEffect, useLayoutEffect, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { mondayOf, shifted } from "./WeekView";

type Tally = { count: number; longest: number; usual: number };
type DayOf = { day: string; seconds: number; of_late: number; usual: number };
type Statistics = {
  from: string;
  to: string;
  days: number;
  days_played: number;
  universe_seconds: number;
  game_seconds: number;
  sittings: Tally;
  streaks: Tally;
  pauses: Tally;
  by_day: DayOf[];
  usual_week: { turn: string; weekdays: number[]; hours: number[][] };
  kinds: { kind: string; days: number; days_played: number; seconds: number }[];
  runs: number;
  crashes: number;
  channels: { channel: string | null; seconds: number }[];
};
type Patch = { version: string; from: string };
type Answer = { statistics: Statistics; first: string; today: string; days: DayOf[]; patches: Patch[] };
// the spans reach back from today: a week or a month just begun has too little in it to say anything
type Span = "month" | "quarter" | "half" | "all" | { patch: string };

// one hue for how much, the more the lighter; told apart from the ground by a gap, not a line
const NONE = "#223140";
const FAINT = "#1d4577";
const STEPS = ["#1757ac", "#257de0", "#519ced", "#9dc8f7"];
// who is who: checked for the colour-blind against this ground, in this order
const SERIES = ["#338ced", "#e76624", "#00a888"];
const REST = "#6b7c8c";
const BARS = "#3d566e";
const WEEKDAYS = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const WEEKDAYS_LONG = ["Mondays", "Tuesdays", "Wednesdays", "Thursdays", "Fridays", "Saturdays", "Sundays"];

/** A length of time: 3 h 11 min; from a hundred hours on, hours alone. */
function long(seconds: number): string {
  const minutes = Math.round(seconds / 60);
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  if (h >= 100) return `${Math.round(minutes / 60).toLocaleString()} h`;
  return h === 0 ? `${m} min` : m === 0 ? `${h} h` : `${h} h ${m} min`;
}
const days = (n: number) => (n === 1 ? "1 day" : `${n} days`);
const date = (day: string, year = false) => new Date(`${day}T12:00:00`).toLocaleDateString(undefined, { day: "numeric", month: "short", ...(year ? { year: "numeric" } : {}) });
const share = (part: number, whole: number) => (whole > 0 ? `${Math.round((part / whole) * 100)}%` : "");
/** The channel as players call it. */
const channelName = (channel: string | null) => (channel === null ? "not known" : channel === "PUB" ? "LIVE" : channel);

/** The days asked for; an end left out is as far as there is anything. */
function ends(span: Span, today: string, patches: Patch[]): { from: string | null; to: string | null } {
  if (span === "month") return { from: shifted(today, -29), to: null };
  if (span === "quarter") return { from: shifted(today, -90), to: null };
  if (span === "half") return { from: shifted(today, -181), to: null };
  if (span === "all") return { from: null, to: null };
  const at = patches.findIndex((p) => p.version === span.patch);
  if (at < 0) return { from: null, to: null };
  const next = patches[at + 1];
  return { from: patches[at].from, to: next ? shifted(next.from, -1) : null };
}

/** The width an element has, kept up as the window is sized. */
function useWidth(): [React.RefObject<HTMLDivElement | null>, number] {
  const box = useRef<HTMLDivElement | null>(null);
  const [width, setWidth] = useState(0);
  useLayoutEffect(() => {
    if (!box.current) return;
    const watch = new ResizeObserver(([entry]) => setWidth(entry.contentRect.width));
    watch.observe(box.current);
    return () => watch.disconnect();
  }, []);
  return [box, width];
}

function Figure({ label, value, children }: { label: string; value: string; children?: ReactNode }) {
  return (
    <div className="figure">
      <div className="label">{label}</div>
      <div className="value">{value}</div>
      {children && <div className="more">{children}</div>}
    </div>
  );
}

/** The days as bars, with the two averages over them. */
function Trend({ byDay, today }: { byDay: DayOf[]; today: string }) {
  const [box, width] = useWidth();
  const [at, setAt] = useState<number | null>(null);
  const height = 190;
  const edge = { left: 34, top: 8, bottom: 20 };
  const plot = Math.max(60, width - edge.left);
  const top = Math.max(2, Math.ceil(Math.max(...byDay.map((d) => Math.max(d.seconds, d.of_late, d.usual))) / 3600));
  const step = top > 12 ? 4 : top > 6 ? 2 : 1;
  const slot = plot / byDay.length;
  const bar = Math.max(1, Math.min(20, slot > 5 ? slot - 2 : slot));
  const x = (i: number) => edge.left + slot * (i + 0.5);
  const y = (seconds: number) => edge.top + (height - edge.top - edge.bottom) * (1 - seconds / 3600 / top);
  const line = (of: "of_late" | "usual") => byDay.map((d, i) => `${i ? "L" : "M"}${x(i).toFixed(1)},${y(d[of]).toFixed(1)}`).join("");
  const every = Math.max(1, Math.ceil(byDay.length / Math.max(2, Math.floor(plot / 90))));
  const last = byDay[byDay.length - 1];
  const shown = at !== null ? byDay[at] : null;
  return (
    <>
      <div
        className="trend"
        ref={box}
        onMouseMove={(e) => {
          const from = e.currentTarget.getBoundingClientRect().left + edge.left;
          const i = Math.floor((e.clientX - from) / slot);
          setAt(i >= 0 && i < byDay.length ? i : null);
        }}
        onMouseLeave={() => setAt(null)}
      >
        {width > 0 && (
          <svg width={width} height={height} role="img" aria-label="Playtime by the day, with the averages of the last 7 and the last 28 days">
            {Array.from({ length: Math.floor(top / step) + 1 }, (_, i) => i * step).map((h) => (
              <g key={h}>
                <line x1={edge.left} x2={width} y1={y(h * 3600)} y2={y(h * 3600)} stroke="var(--line)" strokeWidth={1} />
                <text x={edge.left - 6} y={y(h * 3600) + 4} textAnchor="end" className="tick">
                  {h} h
                </text>
              </g>
            ))}
            {byDay.map((d, i) => d.seconds > 0 && <rect key={d.day} x={x(i) - bar / 2} y={y(d.seconds)} width={bar} height={y(0) - y(d.seconds)} fill={BARS} rx={Math.min(3, bar / 2)} />)}
            {byDay.map((d, i) => i % every === 0 && i + every / 2 < byDay.length && (
              <text key={d.day} x={x(i)} y={height - 4} textAnchor={i === 0 ? "start" : "middle"} className="tick">
                {date(d.day)}
              </text>
            ))}
            {byDay.length > 1 && <path d={line("usual")} fill="none" stroke={SERIES[0]} strokeWidth={2} strokeLinejoin="round" strokeLinecap="round" />}
            {byDay.length > 1 && <path d={line("of_late")} fill="none" stroke={SERIES[1]} strokeWidth={2} strokeLinejoin="round" strokeLinecap="round" />}
            {shown && at !== null && (
              <>
                <line x1={x(at)} x2={x(at)} y1={edge.top} y2={y(0)} stroke="var(--dim)" strokeWidth={1} />
                <circle cx={x(at)} cy={y(shown.usual)} r={4} fill={SERIES[0]} stroke="var(--panel)" strokeWidth={2} />
                <circle cx={x(at)} cy={y(shown.of_late)} r={4} fill={SERIES[1]} stroke="var(--panel)" strokeWidth={2} />
              </>
            )}
          </svg>
        )}
        {shown && at !== null && (
          <div className="tip" style={x(at) > width / 2 ? { right: width - x(at) + 12 } : { left: x(at) + 12 }}>
            <b>{new Date(`${shown.day}T12:00:00`).toLocaleDateString(undefined, { weekday: "short", day: "numeric", month: "short", year: "numeric" })}</b>
            <span>
              <i style={{ background: BARS }} /> Played <em>{shown.seconds > 0 ? long(shown.seconds) : "nothing"}</em>
            </span>
            <span>
              <i className="stroke" style={{ background: SERIES[1] }} /> The 7 days to it <em>{long(shown.of_late)} a day</em>
            </span>
            <span>
              <i className="stroke" style={{ background: SERIES[0] }} /> The 28 days to it <em>{long(shown.usual)} a day</em>
            </span>
          </div>
        )}
      </div>
      <div className="key">
        <span>
          <i style={{ background: BARS }} /> played that day
        </span>
        <span>
          <i className="stroke" style={{ background: SERIES[1] }} /> the last 7 days, a day
        </span>
        <span>
          <i className="stroke" style={{ background: SERIES[0] }} /> the last 28 days, a day: your usual
        </span>
      </div>
      {last && (
        <p className="reading">
          {last.day === today ? "The last 7 days" : `The 7 days to ${date(last.day)}`}: <b>{long(last.of_late)} a day</b>. Your usual: <b>{long(last.usual)}</b>.{" "}
          {Math.abs(last.of_late - last.usual) < 300 ? "Much as ever." : last.of_late > last.usual ? "More than you usually play." : "Less than you usually play."}
        </p>
      )}
    </>
  );
}

/** A square a day, the weeks side by side: the last year at the least, the span standing out among it. */
function YearOfDays({ days, from, to, today }: { days: DayOf[]; from: string; to: string; today: string }) {
  const since = from < shifted(today, -370) ? from : shifted(today, -370);
  const byDay = days.filter((d) => d.day >= since);
  const most = Math.max(1, ...byDay.map((d) => d.seconds));
  const first = mondayOf(byDay[0].day);
  const of = new Map(byDay.map((d) => [d.day, d]));
  const weeks = Math.ceil((byDay.length + ((new Date(`${byDay[0].day}T12:00:00`).getDay() + 6) % 7)) / 7);
  const end = useRef<HTMLDivElement | null>(null);
  // the latest weeks are the ones in sight
  // in braces: a newer browser's scrollTo gives back a promise, and what an effect gives back is called as its undoing
  useEffect(() => {
    end.current?.scrollTo({ left: end.current.scrollWidth });
  }, [byDay.length]);
  return (
    <>
      <div className="year" ref={end}>
        <div className="weekdays">
          {WEEKDAYS.map((name, i) => (
            <span key={name}>{i % 2 === 0 ? name : ""}</span>
          ))}
        </div>
        {Array.from({ length: weeks }, (_, w) => {
          const monday = shifted(first, w * 7);
          const month = new Date(`${monday}T12:00:00`);
          return (
            <div className="col" key={monday}>
              <span className="month">{month.getDate() <= 7 ? month.toLocaleDateString(undefined, { month: "short" }) : ""}</span>
              {[0, 1, 2, 3, 4, 5, 6].map((d) => {
                const day = of.get(shifted(monday, d));
                if (!day) return <i key={d} className="out" />;
                const step = day.seconds === 0 ? NONE : STEPS[Math.min(3, Math.floor((day.seconds / most) * 4))];
                return <i key={d} className={day.day < from || day.day > to ? "aside" : ""} style={{ background: step }} title={`${date(day.day, true)}: ${day.seconds > 0 ? long(day.seconds) : "nothing"}`} />;
              })}
            </div>
          );
        })}
      </div>
      <div className="key">
        <span>
          nothing <i style={{ background: NONE }} />
          {STEPS.map((step) => (
            <i key={step} style={{ background: step }} />
          ))}{" "}
          {long(most)}
        </span>
      </div>
    </>
  );
}

/** The week as a grid of hours, from the hour the day turns over. */
function UsualWeek({ week }: { week: Statistics["usual_week"] }) {
  const [hour, minute] = week.turn.split(":").map(Number);
  const clock = (i: number) => `${String((hour + i) % 24).padStart(2, "0")}:${String(minute).padStart(2, "0")}`;
  return (
    <>
      <div className="usual-week">
        <span />
        {WEEKDAYS.map((name) => (
          <span key={name} className="head">
            {name}
          </span>
        ))}
        {Array.from({ length: 24 }, (_, i) => [
          <span key={`h${i}`} className="hour">
            {i % 3 === 0 ? clock(i) : ""}
          </span>,
          ...WEEKDAYS.map((_, d) => {
            const count = week.hours[d][i];
            const of = week.weekdays[d];
            // now and then is not a habit: under one time in eight it is only hinted at
            const step = count === 0 || of === 0 ? NONE : count / of < 0.125 ? FAINT : STEPS[Math.min(3, Math.floor((count / of) * 4))];
            return <i key={`${d}-${i}`} style={{ background: step }} title={of === 0 ? "" : `${WEEKDAYS_LONG[d]} at ${clock(i)}: ${count} of ${of}`} />;
          }),
        ])}
      </div>
      <div className="key">
        <span>
          never <i style={{ background: NONE }} />
          <i style={{ background: FAINT }} />
          {STEPS.map((step) => (
            <i key={step} style={{ background: step }} />
          ))}{" "}
          every time
        </span>
      </div>
    </>
  );
}

/** One bar split in parts, each named beneath it. */
function Split({ parts }: { parts: { name: string; seconds: number; colour: string }[] }) {
  const whole = parts.reduce((sum, p) => sum + p.seconds, 0);
  return (
    <div className="split">
      <div className="bar">
        {parts.map((p) => p.seconds > 0 && <i key={p.name} style={{ background: p.colour, flexGrow: p.seconds }} title={`${p.name}: ${long(p.seconds)}, ${share(p.seconds, whole)}`} />)}
      </div>
      <div className="key">
        {parts.map((p) => (
          <span key={p.name}>
            <i style={{ background: p.colour }} /> {p.name} <em>{long(p.seconds)}</em> {share(p.seconds, whole)}
          </span>
        ))}
      </div>
    </div>
  );
}

export default function Statistics({ today }: { today: string }) {
  const [span, setSpan] = useState<Span>("quarter");
  const [answer, setAnswer] = useState<Answer | null>(null);
  const patches = answer?.patches ?? [];
  const key = typeof span === "string" ? span : `patch ${span.patch}`;

  useEffect(() => {
    let last = true;
    const ask = () => {
      invoke<Answer | null>("statistics", ends(span, today, patches)).then((a) => last && a && setAnswer(a));
    };
    ask();
    // the history is judged anew when something was played: the sums follow
    const stop = listen("history", ask);
    return () => {
      last = false;
      stop.then((off) => off());
    };
    // a patch's days are looked up in the patches known: asked again when they first come
  }, [key, today, patches.length]);

  if (!answer) return <p className="dim">Adding up…</p>;
  const s = answer.statistics;
  const none = s.universe_seconds === 0;
  const spans: [Span, string][] = [
    ["month", "30 days"],
    ["quarter", "3 months"],
    ["half", "6 months"],
    ["all", "Everything"],
  ];
  // the first channels each have their colour, always the same; the rest are one
  const order = ["PUB", "PTU"];
  const channels = [...s.channels].sort((a, b) => (order.indexOf(a.channel ?? "") + 1 || 9) - (order.indexOf(b.channel ?? "") + 1 || 9));
  const colour = (channel: string | null) => (channel === "PUB" ? SERIES[0] : channel === "PTU" ? SERIES[1] : channel === null ? REST : SERIES[2]);

  return (
    <div className="statistics">
      <div className="row spans">
        {spans.map(([which, name]) => (
          <button key={name} className={span === which ? "main" : "plain"} onClick={() => setSpan(which)}>
            {name}
          </button>
        ))}
        {patches.length > 0 && (
          <select className={typeof span === "object" ? "on" : ""} value={typeof span === "object" ? span.patch : ""} onChange={(e) => e.target.value && setSpan({ patch: e.target.value })}>
            <option value="">A patch…</option>
            {[...patches].reverse().map((p) => (
              <option key={p.version} value={p.version}>
                {p.version}, from {date(p.from, true)}
              </option>
            ))}
          </select>
        )}
        <span className="dim range">
          {date(s.from, true)} to {s.to === answer.today ? "today" : date(s.to, true)}
        </span>
      </div>

      <div className="figures">
        <Figure label="In the 'verse" value={long(s.universe_seconds)}>
          {!none && <>{long((s.universe_seconds / s.days) * 7)} a week</>}
        </Figure>
        <Figure label="Days played" value={`${s.days_played} of ${s.days}`}>
          {!none && <>{long(s.universe_seconds / s.days_played)} on a day played</>}
        </Figure>
        <Figure label="Sittings" value={String(s.sittings.count)}>
          {!none && (
            <>
              longest {long(s.sittings.longest)}
              <br />
              usual {long(s.sittings.usual)}
            </>
          )}
        </Figure>
        <Figure label="Longest streak" value={s.streaks.count ? days(s.streaks.longest) : "none"}>
          {s.streaks.count > 0 && <>played in a row; usual {days(s.streaks.usual)}</>}
        </Figure>
        <Figure label="Longest pause" value={s.pauses.count ? days(s.pauses.longest) : "none"}>
          {s.pauses.count > 0 && <>not played; usual {days(s.pauses.usual)}</>}
        </Figure>
      </div>

      {none ? (
        <p className="dim">Nothing was played in these days.</p>
      ) : (
        <>
          <h2>The trend</h2>
          <div className="panel">
            <Trend byDay={s.by_day} today={answer.today} />
          </div>

          <div className="pair">
            <div className="of-days">
              <h2>The days</h2>
              <div className="panel">
                <YearOfDays days={answer.days} from={s.from} to={s.to} today={answer.today} />
              </div>
            </div>
            <div className="of-week">
              <h2>The usual week</h2>
              <div className="panel">
                <p className="dim small">On how many of these days you were in the 'verse at that hour. The day begins at {s.usual_week.turn}.</p>
                <UsualWeek week={s.usual_week} />
              </div>
            </div>
            <div className="of-rest">
              <h2>Kinds of day</h2>
              <div className="panel">
                <table className="kinds">
                  <thead>
                    <tr>
                      <th />
                      <th>Played</th>
                      <th>In all</th>
                      <th>On a day played</th>
                    </tr>
                  </thead>
                  <tbody>
                    {s.kinds.map((k) => (
                      <tr key={k.kind}>
                        <td>{k.kind}</td>
                        <td>
                          {k.days_played} of {k.days}
                        </td>
                        <td>{long(k.seconds)}</td>
                        <td>{k.days_played ? long(k.seconds / k.days_played) : "–"}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>

              <h2>The game's own</h2>
              <div className="panel">
                <p className="small">With the game running: {long(s.game_seconds)}</p>
                <Split
                  parts={[
                    { name: "in the 'verse", seconds: s.universe_seconds, colour: SERIES[0] },
                    { name: "menus, loading, the queue", seconds: Math.max(0, s.game_seconds - s.universe_seconds), colour: REST },
                  ]}
                />
                <p className="small">Where you played</p>
                <Split parts={channels.map((c) => ({ name: channelName(c.channel), seconds: c.seconds, colour: colour(c.channel) }))} />
                <p className="small">
                  The game was started {s.runs} {s.runs === 1 ? "time" : "times"}; {s.crashes === 0 ? "every time it ended as it should." : `${s.crashes} ${s.crashes === 1 ? "time" : "times"} it ended without a goodbye: a crash, or a kill.`}
                </p>
              </div>
            </div>
          </div>
        </>
      )}
    </div>
  );
}
