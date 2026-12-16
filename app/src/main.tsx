import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import Fault, { note } from "./Fault";
import Splash from "./Splash";

// one front, two windows: the splash is asked for by its address
const splash = window.location.search.includes("splash");

// what goes wrong outside of drawing is written down as well
window.addEventListener("error", (e) => note(`the window: ${e.message} at ${e.filename}:${e.lineno}`));
window.addEventListener("unhandledrejection", (e) => note(`the window, unanswered: ${e.reason instanceof Error ? (e.reason.stack ?? e.reason.message) : String(e.reason)}`));

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <Fault>{splash ? <Splash /> : <App />}</Fault>
  </React.StrictMode>,
);
