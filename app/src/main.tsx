import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import Splash from "./Splash";

// one front, two windows: the splash is asked for by its address
const splash = window.location.search.includes("splash");

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    {splash ? <Splash /> : <App />}
  </React.StrictMode>,
);
