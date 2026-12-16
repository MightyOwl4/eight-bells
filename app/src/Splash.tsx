import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import "./app.css";

type Words = { title: string; body: string };

// Shown in front of the launcher when nothing is left to play with.
// Said once; a click closes it and nothing follows from it.
export default function Splash() {
  const [words, setWords] = useState<Words | null>(null);
  const dismiss = () => invoke("dismiss_splash");

  useEffect(() => {
    invoke<Words | null>("splash").then(setWords);
    const heard = listen<Words>("splash", (e) => setWords(e.payload));
    const onKey = (e: KeyboardEvent) => (e.key === "Escape" || e.key === "Enter") && dismiss();
    window.addEventListener("keydown", onKey);
    return () => {
      window.removeEventListener("keydown", onKey);
      heard.then((off) => off());
    };
  }, []);

  return (
    <main style={{ fontFamily: "system-ui, sans-serif", height: "100vh", boxSizing: "border-box", padding: "1.5rem 1.75rem", background: "#15202b", color: "#e8edf2", display: "flex", flexDirection: "column" }}>
      <small style={{ letterSpacing: "0.12em", textTransform: "uppercase", color: "#d9a400" }}>Eight Bells</small>
      <h1 style={{ margin: "0.4rem 0 0.5rem", fontSize: "1.6rem" }}>{words?.title ?? " "}</h1>
      <p style={{ margin: 0, color: "#b6c2cf", flex: 1 }}>{words?.body}</p>
      <div style={{ textAlign: "right" }}>
        <button autoFocus onClick={dismiss} style={{ font: "inherit", padding: "0.45rem 1.4rem", borderRadius: 6, border: "1px solid #d9a400", background: "transparent", color: "#e8edf2", cursor: "pointer" }}>
          Understood
        </button>
      </div>
    </main>
  );
}
